const isError = (thrown) => {
  try {
    return thrown instanceof Error || Object.prototype.toString.call(thrown) === "[object Error]";
  } catch {
    return false;
  }
};

const describeThrown = (thrown) => {
  try {
    return String(thrown);
  } catch {
    return "non-error value";
  }
};

const hostDefect = (thrown) => (isError(thrown) ? thrown : new Error(describeThrown(thrown), { cause: thrown }));

export const newRuntime = () => ({ priority: [], ready: [], draining: false });

function drain(runtime) {
  if (runtime.draining) return;
  runtime.draining = true;
  try {
    while (runtime.priority.length || runtime.ready.length) {
      if (runtime.priority.length) runtime.priority.pop()();
      else if (runtime.ready.length === 1) runtime.ready.pop()();
      else {
        const empty = runtime.priority;
        runtime.priority = runtime.ready.reverse();
        runtime.ready = empty;
      }
    }
  } finally {
    runtime.draining = false;
  }
}

function schedule(fiber) {
  fiber.runtime.priority.push(() => run(fiber));
  drain(fiber.runtime);
}

function createFiber(runtime, step) {
  return {
    runtime,
    step,
    status: "Suspended",
    stack: [],
    interrupted: false,
    masked: 0,
    tick: 0,
    scope: null,
    listeners: null,
    exit: null,
    observed: false,
  };
}

export const makeFiber = (runtime) => (step) => () => createFiber(runtime, step);

function notify(listener, exit) {
  try {
    listener(exit);
  } catch (thrown) {
    const error = hostDefect(thrown);
    setTimeout(() => { throw error; }, 0);
  }
}

function onComplete(fiber, listener) {
  if (fiber.status === "Completed") {
    notify(listener, fiber.exit);
    return () => {};
  }
  const listeners = fiber.listeners ??= new Set();
  listeners.add(listener);
  return () => { listeners.delete(listener); };
}

function complete(fiber, exit) {
  fiber.status = "Completed";
  fiber.exit = exit;
  fiber.scope = null;
  fiber.step = null;
  const listeners = fiber.listeners;
  fiber.listeners = null;
  if (listeners) {
    for (const listener of [...listeners]) notify(listener, exit);
    listeners.clear();
  }
  if (exit.tag === "Died" && !fiber.observed) {
    setTimeout(() => {
      if (!fiber.observed) throw exit._1;
    }, 0);
  }
}

export const launchFiber = (fiber) => (onUncaught) => () => {
  onComplete(fiber, (exit) => {
    if (exit.tag === "Failed") onUncaught(exit._1)();
  });
  schedule(fiber);
};

export const watchFiber = (fiber) => (callback) => () => {
  const detach = onComplete(fiber, (exit) => callback(() => {
    fiber.observed = true;
    return exit;
  })());
  if (fiber.status === "Suspended") schedule(fiber);
  return detach;
};

function enterFinalizer(fiber, saved) {
  fiber.masked++;
  fiber.stack.push({ tag: "Finalized", saved });
}

function requestCancel(fiber, dispatcher) {
  if (fiber.status === "Completed") return;
  fiber.interrupted = true;
  if (fiber.masked) return;
  switch (fiber.status) {
    case "Registering":
      fiber.status = "Cancelling";
      fiber.tick++;
      return;
    case "Runnable":
      fiber.step = "Cancel";
      return;
    case "Suspended":
      fiber.step = "Cancel";
      break;
    case "Pending":
      fiber.tick++;
      enterFinalizer(fiber, "Cancelled");
      break;
    default:
      return;
  }
  fiber.status = "Runnable";
  if (dispatcher) dispatcher.priority.push(() => schedule(fiber));
  else schedule(fiber);
}

function interrupt(fiber, callback, dispatcher) {
  const detach = onComplete(fiber, () => callback());
  requestCancel(fiber, dispatcher);
  return detach;
}

export const killFiber = (fiber) => (callback) => () => interrupt(fiber, callback);

const rightUnit = { tag: "Right", _1: undefined };

export const killStep = (fiber) => ({
  tag: "Async",
  _1: (runtime) => (callback) => () => ({
    tag: "Sync",
    _1: interrupt(fiber, callback(rightUnit), runtime),
  }),
});

function registerAsync(fiber, register) {
  const tick = fiber.tick;
  fiber.status = "Registering";
  const canceler = register(fiber.runtime)((result) => () => {
    if (fiber.tick !== tick) return;
    fiber.tick++;
    fiber.runtime.ready.push(() => {
      if (fiber.tick !== tick + 1) return;
      fiber.status = "Runnable";
      fiber.step = { tag: result.tag === "Left" ? "Throw" : "Pure", _1: result._1 };
      run(fiber);
    });
    drain(fiber.runtime);
  })();
  if (fiber.status === "Cancelling" || (fiber.interrupted && !fiber.masked && fiber.tick === tick)) {
    fiber.tick++;
    fiber.status = "Running";
    enterFinalizer(fiber, "Cancelled");
    return canceler;
  }
  fiber.step = canceler;
  fiber.status = "Pending";
  return null;
}

function fork(fiber, step) {
  const child = createFiber(fiber.runtime, step._1);
  fiber.step = { tag: "Pure", _1: step._2(child) };
  fiber.status = "Runnable";
  schedule(fiber);
  const scope = fiber.scope;
  if (scope) {
    if (scope.closing) return requestCancel(child);
    child.scope = scope;
    scope.children.add(child);
    onComplete(child, () => {
      scope.children.delete(child);
      if (!scope.children.size && scope.closing) scope.closing();
    });
  }
  schedule(child);
}

function closeScope(scope) {
  return {
    tag: "Async",
    _1: () => (callback) => () => {
      scope.closing = callback(rightUnit);
      for (const child of scope.children) requestCancel(child);
      return { tag: "Pure", _1: undefined };
    },
  };
}

function release(conditions, resource, exit) {
  switch (exit.tag) {
    case "Succeeded": return conditions.completed(exit._1)(resource);
    case "Failed": return conditions.failed(exit._1)(resource);
    case "Died": return conditions.died(exit._1)(resource);
    default: return conditions.killed(resource);
  }
}

function finalized(saved, exit) {
  if (saved.tag === "Died") return saved;
  if (exit.tag === "Died" || exit === "Cancelled") return exit;
  if (saved.tag === "Succeeded" && exit.tag === "Failed") return exit;
  return saved;
}

function unwind(fiber, exit) {
  for (;;) {
    if (fiber.interrupted && !fiber.masked && exit.tag !== "Died") exit = "Cancelled";
    const frame = fiber.stack.pop();
    if (!frame) {
      complete(fiber, exit);
      return null;
    }
    if (typeof frame === "function") {
      if (exit.tag === "Succeeded") return frame(exit._1);
      continue;
    }
    switch (frame.tag) {
      case "Catch":
        if (exit.tag === "Failed") return frame._2(exit._1);
        break;
      case "Bracket":
        fiber.masked--;
        if (exit.tag === "Succeeded") {
          fiber.stack.push({ tag: "Release", conditions: frame._2, resource: exit._1 });
          if (!fiber.interrupted || fiber.masked) return frame._3(exit._1);
        }
        break;
      case "Release":
        enterFinalizer(fiber, exit);
        return release(frame.conditions, frame.resource, exit);
      case "Scope": {
        const scope = fiber.scope;
        fiber.scope = frame.previous;
        if (scope.children.size) {
          enterFinalizer(fiber, exit);
          return closeScope(scope);
        }
        break;
      }
      case "Finalized":
        fiber.masked--;
        exit = finalized(frame.saved, exit);
        break;
    }
  }
}

function succeed(fiber, value) {
  const stack = fiber.stack;
  if (typeof stack[stack.length - 1] === "function") return stack.pop()(value);
  return unwind(fiber, { tag: "Succeeded", _1: value });
}

function run(fiber) {
  if (fiber.status === "Completed" || fiber.status === "Pending") return;
  let step = fiber.step;
  fiber.step = null;
  fiber.status = "Running";
  let defect = null;
  for (;;) {
    try {
      if (defect) step = unwind(fiber, defect);
      while (step !== null) {
        switch (step.tag ?? step) {
          case "Bind": {
            const inner = step._1.tag === "Run" ? step._1._1() : step._1;
            if (inner.tag === "Pure") step = step._2(inner._1);
            else if (inner.tag === "Sync") step = step._2(inner._1());
            else {
              fiber.stack.push(step._2);
              step = inner;
            }
            break;
          }
          case "Run":
            step = step._1();
            break;
          case "Pure":
            step = succeed(fiber, step._1);
            break;
          case "Sync":
            step = succeed(fiber, step._1());
            break;
          case "Fallible": {
            const result = step._1();
            step = result.tag === "Left"
              ? unwind(fiber, { tag: "Failed", _1: result._1 })
              : succeed(fiber, result._1);
            break;
          }
          case "Throw":
            step = unwind(fiber, { tag: "Failed", _1: step._1 });
            break;
          case "Async":
            step = registerAsync(fiber, step._1);
            break;
          case "Catch":
          case "Bracket":
            if (step.tag === "Bracket") fiber.masked++;
            fiber.stack.push(step);
            step = step._1;
            break;
          case "Supervise":
            fiber.stack.push({ tag: "Scope", previous: fiber.scope });
            fiber.scope = { children: new Set(), closing: null };
            step = step._1;
            break;
          case "Fork":
            fork(fiber, step);
            return;
          case "Cancel":
            step = unwind(fiber, "Cancelled");
            break;
          default:
            throw new Error("Unknown fiber step");
        }
      }
      return;
    } catch (thrown) {
      fiber.tick++;
      fiber.status = "Running";
      defect = { tag: "Died", _1: hostDefect(thrown) };
    }
  }
}

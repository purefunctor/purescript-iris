#include "iris.h"

#include <stdlib.h>
#include <string.h>

#define NONE IRIS_UNIT
#define NO_NODE UINT32_MAX

enum {
  PURE,
  THROW,
  CATCH,
  SYNC,
  ASYNC,
  BIND,
  BRACKET,
  FORK,
  SEQUENTIAL,
  MAP,
  APPLY,
  ALT,
  CONS,
  RESUME,
  RELEASE,
  FINALIZER,
  FINALIZED,
};

enum {
  SUSPENDED,
  CONTINUE,
  STEP_BIND,
  STEP_RESULT,
  PENDING,
  RETURN,
  COMPLETED,
};

enum {
  UTIL_IS_LEFT,
  UTIL_FROM_LEFT,
  UTIL_FROM_RIGHT,
  UTIL_LEFT,
  UTIL_RIGHT,
};

static iris_value node(uint32_t tag, uint32_t count, iris_value first, iris_value second, iris_value third) {
  iris_object *object = iris_alloc(sizeof(iris_object) + count * sizeof(iris_value));
  object->count = 1;
  object->meta = IRIS_META(IRIS_KIND_DATA, count, tag);
  iris_value values[3] = {first, second, third};
  for (uint32_t index = 0; index < count; index++) {
    iris_fields(object)[index] = values[index];
  }
  return iris_from_object(object);
}

static uint32_t node_tag(iris_value value) { return IRIS_TAG(iris_as_object(value)); }

static iris_value node_field(iris_value value, uint32_t index) { return iris_fields(iris_as_object(value))[index]; }

static iris_value take_field(iris_value value, uint32_t index) {
  iris_value field = iris_dup(node_field(value, index));
  iris_drop(value);
  return field;
}

static void replace(iris_value *slot, iris_value value) {
  iris_value previous = *slot;
  *slot = value;
  iris_drop(previous);
}

static iris_value util_field(iris_value util, uint32_t which) {
  static uint32_t labels[5] = {UINT32_MAX};
  if (labels[0] == UINT32_MAX) {
    static const char *const names[] = {"isLeft", "fromLeft", "fromRight", "left", "right"};
    for (uint32_t index = 0; index < 5; index++) {
      labels[index] = iris_label(names[index]);
    }
  }
  return iris_record_get((iris_record *)iris_as_object(util), labels[which]);
}

static iris_value util_apply(iris_value util, uint32_t which, iris_value argument) {
  return iris_call_1(iris_dup(util_field(util, which)), argument);
}

static bool is_left(iris_value util, iris_value either) {
  return iris_to_bool(util_apply(util, UTIL_IS_LEFT, iris_dup(either)));
}

static iris_value from_left(iris_value util, iris_value either) {
  return util_apply(util, UTIL_FROM_LEFT, iris_dup(either));
}

static iris_value from_right(iris_value util, iris_value either) {
  return util_apply(util, UTIL_FROM_RIGHT, iris_dup(either));
}

static iris_value make_left(iris_value util, iris_value value) { return util_apply(util, UTIL_LEFT, value); }

static iris_value make_right(iris_value util, iris_value value) { return util_apply(util, UTIL_RIGHT, value); }

static iris_value record_field(iris_value record, const char *name, uint32_t *label) {
  if (*label == UINT32_MAX) {
    *label = iris_label(name);
  }
  return iris_record_get((iris_record *)iris_as_object(record), *label);
}

static iris_closure *closure(void *code, uint32_t arity, uint32_t count, const iris_value captures[]) {
  iris_closure *result = iris_closure_new(arity, code, count);
  for (uint32_t index = 0; index < count; index++) {
    iris_closure_set_capture(result, index, captures[index]);
  }
  return result;
}

static iris_value closure_value(void *code, uint32_t arity, uint32_t count, const iris_value captures[]) {
  return iris_from_object(&closure(code, arity, count, captures)->header);
}

static iris_value noop_code(iris_closure *self) {
  (void)self;
  return IRIS_UNIT;
}

static iris_value noop_effect(void) { return closure_value((void *)noop_code, 0, 0, NULL); }

static iris_value non_canceler_code(iris_closure *self, iris_value error) {
  (void)self;
  (void)error;
  return node(PURE, 1, IRIS_UNIT, NONE, NONE);
}

static iris_value non_canceler(void) { return closure_value((void *)non_canceler_code, 1, 0, NULL); }

static bool try_call(iris_value function, bool has_argument, iris_value argument, iris_value *result) {
  iris_handler handler;
  handler.previous = iris_current_handler;
  handler.error = IRIS_UNIT;
  iris_current_handler = &handler;
  if (setjmp(handler.buffer) == 0) {
    iris_value value = has_argument ? iris_call_1(function, argument) : iris_call_0(function);
    iris_current_handler = handler.previous;
    *result = value;
    return true;
  }

  iris_current_handler = handler.previous;
  *result = handler.error;
  return false;
}

static iris_value throw_code(iris_closure *self) { iris_throw(iris_dup(iris_closure_capture(self, 0))); }

static void throw_later(iris_value error) {
  iris_closure *action = closure((void *)throw_code, 0, 1, &error);
  iris_timer_start(0.0, false, &action->header);
  iris_drop_object(&action->header);
}

static void run_effect(iris_value effect) {
  iris_value result;
  if (try_call(effect, false, IRIS_UNIT, &result)) {
    iris_drop(result);
  } else {
    throw_later(result);
  }
}

#define SCHEDULER_LIMIT 1024

static iris_value scheduler_queue[SCHEDULER_LIMIT];
static uint32_t scheduler_size;
static uint32_t scheduler_index;
static bool scheduler_draining;

static void scheduler_drain(void) {
  scheduler_draining = true;
  while (scheduler_size != 0) {
    scheduler_size--;
    iris_value thunk = scheduler_queue[scheduler_index];
    scheduler_queue[scheduler_index] = NONE;
    scheduler_index = (scheduler_index + 1) % SCHEDULER_LIMIT;
    iris_drop(iris_call_0(thunk));
  }
  scheduler_draining = false;
}

static void scheduler_enqueue(iris_value thunk) {
  if (scheduler_size == SCHEDULER_LIMIT) {
    bool draining = scheduler_draining;
    scheduler_drain();
    scheduler_draining = draining;
  }

  scheduler_queue[(scheduler_index + scheduler_size) % SCHEDULER_LIMIT] = thunk;
  scheduler_size++;

  if (!scheduler_draining) {
    scheduler_drain();
  }
}

typedef struct join_entry {
  uint32_t id;
  bool rethrow;
  iris_value handler;
} join_entry;

typedef struct fiber {
  iris_foreign foreign;
  iris_value util;
  iris_value supervisor;
  uint32_t status;
  uint32_t run_tick;
  iris_value step;
  iris_value fail;
  iris_value interrupt;
  iris_value bind_head;
  iris_value bind_tail;
  iris_value attempts;
  uint32_t bracket_count;
  uint32_t join_id;
  bool rethrow;
  join_entry *joins;
  uint32_t join_count;
  uint32_t join_capacity;
  struct join_token *token;
} fiber;

typedef struct join_token {
  iris_foreign foreign;
  fiber *target;
} join_token;

static void join_token_release(iris_foreign *foreign, iris_release_context *context) {
  (void)foreign;
  (void)context;
}

static void fiber_release(iris_foreign *foreign, iris_release_context *context) {
  fiber *self = (fiber *)foreign;
  iris_value values[] = {self->util,     self->supervisor, self->step,      self->fail,
                         self->interrupt, self->bind_head,  self->bind_tail, self->attempts};
  for (uint32_t index = 0; index < sizeof values / sizeof values[0]; index++) {
    iris_release_value(context, values[index]);
  }
  for (uint32_t index = 0; index < self->join_count; index++) {
    iris_release_value(context, self->joins[index].handler);
  }
  free(self->joins);
  if (self->token != NULL) {
    self->token->target = NULL;
    iris_release_value(context, iris_from_object(&self->token->foreign.header));
  }
}

static iris_value fiber_value(fiber *self) {
  iris_dup_object(&self->foreign.header);
  return iris_from_object(&self->foreign.header);
}

static fiber *as_fiber(iris_value value) { return (fiber *)iris_as_object(value); }

static fiber *fiber_new(iris_value util, iris_value supervisor, iris_value aff) {
  fiber *self = (fiber *)iris_foreign_new(sizeof(fiber), fiber_release);
  self->util = util;
  self->supervisor = supervisor;
  self->status = SUSPENDED;
  self->run_tick = 0;
  self->step = aff;
  self->fail = NONE;
  self->interrupt = NONE;
  self->bind_head = NONE;
  self->bind_tail = NONE;
  self->attempts = NONE;
  self->bracket_count = 0;
  self->join_id = 0;
  self->rethrow = true;
  self->joins = NULL;
  self->join_count = 0;
  self->join_capacity = 0;
  self->token = NULL;
  return self;
}

static void fiber_run(fiber *self, uint32_t local_tick);
static void supervisor_register(iris_value supervisor, fiber *child);
static iris_value sequential(iris_value util, iris_value supervisor, iris_value par);
static iris_value fiber_record(fiber *self);
static void fiber_start(fiber *self);

static iris_value fiber_resume_code(iris_closure *self) {
  fiber *target = as_fiber(iris_closure_capture(self, 0));
  uint32_t local_tick = (uint32_t)iris_to_int(iris_closure_capture(self, 1));
  if (target->run_tick != local_tick + 1) {
    return IRIS_UNIT;
  }

  target->status = STEP_RESULT;
  replace(&target->step, iris_dup(iris_closure_capture(self, 2)));
  fiber_run(target, target->run_tick);
  return IRIS_UNIT;
}

static iris_value fiber_resolve_code(iris_closure *self) {
  fiber *target = as_fiber(iris_closure_capture(self, 0));
  uint32_t local_tick = (uint32_t)iris_to_int(iris_closure_capture(self, 1));
  if (target->run_tick != local_tick) {
    return IRIS_UNIT;
  }

  target->run_tick++;
  iris_value captures[] = {fiber_value(target), iris_from_int((int32_t)local_tick),
                           iris_dup(iris_closure_capture(self, 2))};
  scheduler_enqueue(closure_value((void *)fiber_resume_code, 0, 3, captures));
  return IRIS_UNIT;
}

static iris_value fiber_callback_code(iris_closure *self, iris_value result) {
  iris_value captures[] = {iris_dup(iris_closure_capture(self, 0)), iris_closure_capture(self, 1),
                           iris_dup(result)};
  return closure_value((void *)fiber_resolve_code, 0, 3, captures);
}

static bool try_async(iris_value function, iris_value callback, iris_value *result) {
  iris_handler handler;
  handler.previous = iris_current_handler;
  handler.error = IRIS_UNIT;
  iris_current_handler = &handler;
  if (setjmp(handler.buffer) == 0) {
    iris_value action = iris_call_1(function, callback);
    iris_value canceler = iris_call_0(action);
    iris_current_handler = handler.previous;
    *result = canceler;
    return true;
  }

  iris_current_handler = handler.previous;
  *result = handler.error;
  return false;
}

static iris_value run_async(fiber *self, iris_value function, uint32_t local_tick) {
  iris_value captures[] = {fiber_value(self), iris_from_int((int32_t)local_tick)};
  iris_value callback = closure_value((void *)fiber_callback_code, 1, 2, captures);
  iris_value result;
  iris_dup_object(iris_as_object(callback));
  if (try_async(function, callback, &result)) {
    iris_drop(callback);
    return result;
  }

  iris_value resume = iris_call_1(callback, make_left(self->util, result));
  iris_drop(iris_call_0(resume));
  return non_canceler();
}

static void pop_bind(fiber *self) {
  if (self->bind_tail == NONE) {
    self->bind_head = NONE;
    return;
  }

  iris_value tail = self->bind_tail;
  self->bind_head = iris_dup(node_field(tail, 0));
  self->bind_tail = iris_dup(node_field(tail, 1));
  iris_drop(tail);
}

static void push_attempt(fiber *self, iris_value attempt) {
  if (self->bind_head == NONE) {
    self->attempts = node(CONS, 3, attempt, self->attempts, iris_dup(self->interrupt));
  } else {
    iris_value resume = node(RESUME, 2, self->bind_head, self->bind_tail, NONE);
    iris_value rest = node(CONS, 3, resume, self->attempts, iris_dup(self->interrupt));
    self->attempts = node(CONS, 3, attempt, rest, iris_dup(self->interrupt));
  }
  self->bind_head = NONE;
  self->bind_tail = NONE;
}

static bool interrupted_since(fiber *self, iris_value status) {
  return self->interrupt != NONE && self->interrupt != status && self->bracket_count == 0;
}

static iris_value throw_unless_handled_code(iris_closure *self) {
  fiber *target = as_fiber(iris_closure_capture(self, 0));
  if (target->rethrow) {
    iris_throw(from_left(target->util, target->step));
  }
  return IRIS_UNIT;
}

static void fiber_continue(fiber *self) {
  iris_value step = self->step;
  switch (node_tag(step)) {
  case BIND:
    if (self->bind_head != NONE) {
      self->bind_tail = node(CONS, 2, self->bind_head, self->bind_tail, NONE);
    }
    self->bind_head = iris_dup(node_field(step, 1));
    self->status = CONTINUE;
    self->step = take_field(step, 0);
    break;

  case PURE:
    if (self->bind_head == NONE) {
      self->status = RETURN;
      self->step = make_right(self->util, take_field(step, 0));
    } else {
      self->status = STEP_BIND;
      self->step = take_field(step, 0);
    }
    break;

  case SYNC: {
    self->status = STEP_RESULT;
    iris_value result;
    self->step = NONE;
    bool succeeded = try_call(take_field(step, 0), false, IRIS_UNIT, &result);
    replace(&self->step, succeeded ? make_right(self->util, result) : make_left(self->util, result));
    break;
  }

  case THROW:
    self->status = RETURN;
    self->fail = make_left(self->util, take_field(step, 0));
    self->step = NONE;
    break;

  case CATCH:
    self->step = iris_dup(node_field(step, 0));
    push_attempt(self, step);
    self->status = CONTINUE;
    break;

  case BRACKET:
    self->bracket_count++;
    self->step = iris_dup(node_field(step, 0));
    push_attempt(self, step);
    self->status = CONTINUE;
    break;

  case FORK: {
    self->status = STEP_RESULT;
    self->step = NONE;
    fiber *child = fiber_new(iris_dup(self->util), iris_dup(self->supervisor), iris_dup(node_field(step, 1)));
    if (self->supervisor != NONE) {
      supervisor_register(self->supervisor, child);
    }
    if (iris_to_bool(node_field(step, 0))) {
      fiber_start(child);
    }
    iris_drop(step);
    replace(&self->step, make_right(self->util, fiber_record(child)));
    iris_drop_object(&child->foreign.header);
    break;
  }

  case SEQUENTIAL:
    self->status = CONTINUE;
    self->step = sequential(iris_dup(self->util), iris_dup(self->supervisor), take_field(step, 0));
    break;

  default:
    iris_fail("invariant violated: a fiber stepped into an unknown Aff node");
  }
}

static void fiber_return(fiber *self) {
  replace(&self->bind_head, NONE);
  replace(&self->bind_tail, NONE);

  if (self->attempts == NONE) {
    self->status = COMPLETED;
    if (self->interrupt != NONE) {
      replace(&self->step, iris_dup(self->interrupt));
    } else if (self->fail != NONE) {
      replace(&self->step, iris_dup(self->fail));
    }
    return;
  }

  iris_value attempts = self->attempts;
  iris_value status = iris_dup(node_field(attempts, 2));
  iris_value attempt = iris_dup(node_field(attempts, 0));
  self->attempts = iris_dup(node_field(attempts, 1));
  iris_drop(attempts);

  switch (node_tag(attempt)) {
  case CATCH:
    if (interrupted_since(self, status)) {
      self->status = RETURN;
    } else if (self->fail != NONE) {
      self->status = CONTINUE;
      iris_value error = from_left(self->util, self->fail);
      replace(&self->fail, NONE);
      replace(&self->step, iris_call_1(iris_dup(node_field(attempt, 1)), error));
    }
    break;

  case RESUME:
    if (interrupted_since(self, status) || self->fail != NONE) {
      self->status = RETURN;
    } else {
      self->bind_head = iris_dup(node_field(attempt, 0));
      self->bind_tail = iris_dup(node_field(attempt, 1));
      self->status = STEP_BIND;
      replace(&self->step, from_right(self->util, self->step));
    }
    break;

  case BRACKET:
    self->bracket_count--;
    if (self->fail == NONE) {
      iris_value result = from_right(self->util, self->step);
      iris_value release = node(RELEASE, 2, iris_dup(node_field(attempt, 1)), iris_dup(result), NONE);
      self->attempts = node(CONS, 3, release, self->attempts, iris_dup(status));
      if (self->interrupt == status || self->bracket_count > 0) {
        self->status = CONTINUE;
        replace(&self->step, iris_call_1(iris_dup(node_field(attempt, 2)), result));
      } else {
        iris_drop(result);
      }
    }
    break;

  case RELEASE: {
    static uint32_t killed_label = UINT32_MAX;
    static uint32_t failed_label = UINT32_MAX;
    static uint32_t completed_label = UINT32_MAX;
    iris_value finalized = node(FINALIZED, 2, self->step, self->fail, NONE);
    self->attempts = node(CONS, 3, finalized, self->attempts, iris_dup(self->interrupt));
    self->status = CONTINUE;
    self->step = NONE;
    self->fail = NONE;

    iris_value conditions = node_field(attempt, 0);
    iris_value resource = iris_dup(node_field(attempt, 1));
    iris_value handler;
    iris_value argument;
    if (interrupted_since(self, status)) {
      handler = record_field(conditions, "killed", &killed_label);
      argument = from_left(self->util, self->interrupt);
    } else if (node_field(finalized, 1) != NONE) {
      handler = record_field(conditions, "failed", &failed_label);
      argument = from_left(self->util, node_field(finalized, 1));
    } else {
      handler = record_field(conditions, "completed", &completed_label);
      argument = from_right(self->util, node_field(finalized, 0));
    }
    self->step = iris_call_2(iris_dup(handler), argument, resource);
    self->bracket_count++;
    break;
  }

  case FINALIZER: {
    self->bracket_count++;
    iris_value finalized = node(FINALIZED, 2, self->step, iris_dup(self->fail), NONE);
    self->attempts = node(CONS, 3, finalized, self->attempts, iris_dup(self->interrupt));
    self->status = CONTINUE;
    self->step = iris_dup(node_field(attempt, 0));
    break;
  }

  case FINALIZED:
    self->bracket_count--;
    self->status = RETURN;
    replace(&self->step, iris_dup(node_field(attempt, 0)));
    replace(&self->fail, iris_dup(node_field(attempt, 1)));
    break;

  default:
    iris_fail("invariant violated: a fiber returned into an unknown attempt");
  }

  iris_drop(attempt);
  iris_drop(status);
}

static void fiber_complete(fiber *self) {
  join_entry *joins = self->joins;
  uint32_t join_count = self->join_count;
  self->joins = NULL;
  self->join_count = 0;
  self->join_capacity = 0;
  for (uint32_t index = 0; index < join_count; index++) {
    self->rethrow = self->rethrow && joins[index].rethrow;
    run_effect(iris_call_1(joins[index].handler, iris_dup(self->step)));
  }
  free(joins);

  if (self->interrupt != NONE && self->fail != NONE) {
    throw_later(from_left(self->util, self->fail));
  } else if (is_left(self->util, self->step) && self->rethrow) {
    iris_value captures[] = {fiber_value(self)};
    iris_closure *action = closure((void *)throw_unless_handled_code, 0, 1, captures);
    iris_timer_start(0.0, false, &action->header);
    iris_drop_object(&action->header);
  }
}

static void fiber_run(fiber *self, uint32_t local_tick) {
  iris_dup_object(&self->foreign.header);
  for (;;) {
    switch (self->status) {
    case STEP_BIND: {
      self->status = CONTINUE;
      iris_value function = self->bind_head;
      iris_value argument = self->step;
      self->step = NONE;
      pop_bind(self);
      iris_value result;
      bool succeeded = try_call(function, true, argument, &result);
      if (succeeded) {
        replace(&self->step, result);
      } else {
        self->status = RETURN;
        replace(&self->fail, make_left(self->util, result));
        replace(&self->step, NONE);
      }
      break;
    }

    case STEP_RESULT:
      if (is_left(self->util, self->step)) {
        self->status = RETURN;
        replace(&self->fail, self->step);
        self->step = NONE;
      } else if (self->bind_head == NONE) {
        self->status = RETURN;
      } else {
        self->status = STEP_BIND;
        replace(&self->step, from_right(self->util, self->step));
      }
      break;

    case CONTINUE:
      if (node_tag(self->step) == ASYNC) {
        self->status = PENDING;
        iris_value function = take_field(self->step, 0);
        self->step = NONE;
        iris_value canceler = run_async(self, function, local_tick);
        replace(&self->step, canceler);
        iris_drop_object(&self->foreign.header);
        return;
      }
      fiber_continue(self);
      break;

    case RETURN:
      fiber_return(self);
      break;

    case COMPLETED:
      fiber_complete(self);
      iris_drop_object(&self->foreign.header);
      return;

    case SUSPENDED:
      self->status = CONTINUE;
      break;

    case PENDING:
      iris_drop_object(&self->foreign.header);
      return;
    }
  }
}

static iris_value fiber_start_code(iris_closure *self) {
  fiber *target = as_fiber(iris_closure_capture(self, 0));
  fiber_run(target, target->run_tick);
  return IRIS_UNIT;
}

static void fiber_start(fiber *self) {
  if (self->status != SUSPENDED) {
    return;
  }

  if (scheduler_draining) {
    fiber_run(self, self->run_tick);
    return;
  }

  iris_value captures[] = {fiber_value(self)};
  scheduler_enqueue(closure_value((void *)fiber_start_code, 0, 1, captures));
}

static iris_value join_cancel_code(iris_closure *self) {
  fiber *target = ((join_token *)iris_as_object(iris_closure_capture(self, 0)))->target;
  if (target == NULL) {
    return IRIS_UNIT;
  }

  uint32_t id = (uint32_t)iris_to_int(iris_closure_capture(self, 1));
  for (uint32_t index = 0; index < target->join_count; index++) {
    if (target->joins[index].id == id) {
      iris_value handler = target->joins[index].handler;
      memmove(&target->joins[index], &target->joins[index + 1],
              (target->join_count - index - 1) * sizeof *target->joins);
      target->join_count--;
      iris_drop(handler);
      break;
    }
  }
  return IRIS_UNIT;
}

static iris_value fiber_on_complete(fiber *self, bool rethrow, iris_value handler) {
  if (self->status == COMPLETED) {
    self->rethrow = self->rethrow && rethrow;
    iris_drop(iris_call_0(iris_call_1(handler, iris_dup(self->step))));
    return noop_effect();
  }

  if (self->join_count == self->join_capacity) {
    self->join_capacity = self->join_capacity == 0 ? 4 : self->join_capacity * 2;
    self->joins = realloc(self->joins, self->join_capacity * sizeof *self->joins);
    if (self->joins == NULL) {
      iris_fail("out of memory");
    }
  }
  uint32_t id = self->join_id++;
  self->joins[self->join_count++] = (join_entry){id, rethrow, handler};

  if (self->token == NULL) {
    self->token = (join_token *)iris_foreign_new(sizeof(join_token), join_token_release);
    self->token->target = self;
  }
  iris_dup_object(&self->token->foreign.header);
  iris_value captures[] = {iris_from_object(&self->token->foreign.header), iris_from_int((int32_t)id)};
  return closure_value((void *)join_cancel_code, 0, 2, captures);
}

static iris_value kill_handler_code(iris_closure *self, iris_value result) {
  (void)result;
  iris_value util = iris_closure_capture(self, 1);
  return iris_call_1(iris_dup(iris_closure_capture(self, 0)), make_right(util, IRIS_UNIT));
}

static iris_value fiber_kill(fiber *self, iris_value error, iris_value callback) {
  if (self->status == COMPLETED) {
    iris_drop(iris_call_0(iris_call_1(callback, make_right(self->util, IRIS_UNIT))));
    iris_drop(error);
    return noop_effect();
  }

  iris_value captures[] = {callback, iris_dup(self->util)};
  iris_value handler = closure_value((void *)kill_handler_code, 1, 2, captures);
  iris_value canceler = fiber_on_complete(self, false, handler);

  switch (self->status) {
  case SUSPENDED:
    replace(&self->interrupt, make_left(self->util, error));
    self->status = COMPLETED;
    replace(&self->step, iris_dup(self->interrupt));
    fiber_run(self, self->run_tick);
    break;

  case PENDING:
    if (self->interrupt == NONE) {
      self->interrupt = make_left(self->util, iris_dup(error));
    }
    if (self->bracket_count == 0) {
      if (self->step == NONE) {
        iris_string *message = iris_string_from_ascii("step is not a function");
        iris_string *name = iris_string_from_ascii("TypeError");
        iris_value error_value = iris_error_new(message, name);
        iris_drop_object(&message->header);
        iris_drop_object(&name->header);
        iris_throw(error_value);
      }
      iris_value step = self->step;
      self->step = NONE;
      iris_value finalizer = node(FINALIZER, 1, iris_call_1(step, iris_dup(error)), NONE, NONE);
      self->attempts = node(CONS, 3, finalizer, self->attempts, iris_dup(self->interrupt));
      self->status = RETURN;
      replace(&self->fail, NONE);
      fiber_run(self, ++self->run_tick);
    }
    iris_drop(error);
    break;

  default:
    if (self->interrupt == NONE) {
      self->interrupt = make_left(self->util, iris_dup(error));
    }
    if (self->bracket_count == 0) {
      self->status = RETURN;
      replace(&self->step, NONE);
      replace(&self->fail, NONE);
    }
    iris_drop(error);
    break;
  }

  return canceler;
}

static iris_value fiber_join(fiber *self, iris_value callback) {
  iris_value canceler = fiber_on_complete(self, false, callback);
  if (self->status == SUSPENDED) {
    fiber_run(self, self->run_tick);
  }
  return canceler;
}

static iris_value fiber_run_field_code(iris_closure *self) {
  fiber_start(as_fiber(iris_closure_capture(self, 0)));
  return IRIS_UNIT;
}

static iris_value fiber_kill_action_code(iris_closure *self) {
  fiber *target = as_fiber(iris_closure_capture(self, 0));
  return fiber_kill(target, iris_dup(iris_closure_capture(self, 1)), iris_dup(iris_closure_capture(self, 2)));
}

static iris_value fiber_kill_field_code(iris_closure *self, iris_value error, iris_value callback) {
  iris_value captures[] = {iris_dup(iris_closure_capture(self, 0)), iris_dup(error), iris_dup(callback)};
  return closure_value((void *)fiber_kill_action_code, 0, 3, captures);
}

static iris_value fiber_join_action_code(iris_closure *self) {
  return fiber_join(as_fiber(iris_closure_capture(self, 0)), iris_dup(iris_closure_capture(self, 1)));
}

static iris_value fiber_join_field_code(iris_closure *self, iris_value callback) {
  iris_value captures[] = {iris_dup(iris_closure_capture(self, 0)), iris_dup(callback)};
  return closure_value((void *)fiber_join_action_code, 0, 2, captures);
}

static iris_value fiber_on_complete_action_code(iris_closure *self) {
  static uint32_t rethrow_label = UINT32_MAX;
  static uint32_t handler_label = UINT32_MAX;
  iris_value join = iris_closure_capture(self, 1);
  bool rethrow = iris_to_bool(record_field(join, "rethrow", &rethrow_label));
  iris_value handler = iris_dup(record_field(join, "handler", &handler_label));
  return fiber_on_complete(as_fiber(iris_closure_capture(self, 0)), rethrow, handler);
}

static iris_value fiber_on_complete_field_code(iris_closure *self, iris_value join) {
  iris_value captures[] = {iris_dup(iris_closure_capture(self, 0)), iris_dup(join)};
  return closure_value((void *)fiber_on_complete_action_code, 0, 2, captures);
}

static iris_value fiber_is_suspended_code(iris_closure *self) {
  return iris_from_bool(as_fiber(iris_closure_capture(self, 0))->status == SUSPENDED);
}

static iris_value fiber_record(fiber *self) {
  static iris_record_layout layout;
  static const char *const names[] = {"run", "kill", "join", "onComplete", "isSuspended"};
  iris_value captures[] = {fiber_value(self)};
  iris_value values[] = {
      closure_value((void *)fiber_run_field_code, 0, 1, captures),
      closure_value((void *)fiber_kill_field_code, 2, 1, (iris_value[]){fiber_value(self)}),
      closure_value((void *)fiber_join_field_code, 1, 1, (iris_value[]){fiber_value(self)}),
      closure_value((void *)fiber_on_complete_field_code, 1, 1, (iris_value[]){fiber_value(self)}),
      closure_value((void *)fiber_is_suspended_code, 0, 1, (iris_value[]){fiber_value(self)}),
  };
  return iris_from_object(&iris_record_build(&layout, 5, names, values)->header);
}

typedef struct supervised_fiber {
  uint32_t id;
  iris_value fiber;
} supervised_fiber;

typedef struct supervisor {
  iris_foreign foreign;
  iris_value util;
  supervised_fiber *fibers;
  uint32_t fiber_count;
  uint32_t fiber_capacity;
  uint32_t next_fiber;
  int32_t count;
} supervisor;

static void supervisor_release(iris_foreign *foreign, iris_release_context *context) {
  supervisor *self = (supervisor *)foreign;
  iris_release_value(context, self->util);
  for (uint32_t index = 0; index < self->fiber_count; index++) {
    iris_release_value(context, self->fibers[index].fiber);
  }
  free(self->fibers);
}

static supervisor *as_supervisor(iris_value value) { return (supervisor *)iris_as_object(value); }

static iris_value supervisor_value(supervisor *self) {
  iris_dup_object(&self->foreign.header);
  return iris_from_object(&self->foreign.header);
}

static iris_value supervisor_forget_code(iris_closure *self) {
  supervisor *target = as_supervisor(iris_closure_capture(self, 0));
  uint32_t id = (uint32_t)iris_to_int(iris_closure_capture(self, 1));
  target->count--;
  for (uint32_t index = 0; index < target->fiber_count; index++) {
    if (target->fibers[index].id == id) {
      iris_value removed = target->fibers[index].fiber;
      memmove(&target->fibers[index], &target->fibers[index + 1],
              (target->fiber_count - index - 1) * sizeof *target->fibers);
      target->fiber_count--;
      iris_drop(removed);
      break;
    }
  }
  return IRIS_UNIT;
}

static iris_value supervisor_handler_code(iris_closure *self, iris_value result) {
  (void)result;
  iris_value captures[] = {iris_dup(iris_closure_capture(self, 0)), iris_closure_capture(self, 1)};
  return closure_value((void *)supervisor_forget_code, 0, 2, captures);
}

static void supervisor_register(iris_value value, fiber *child) {
  supervisor *self = as_supervisor(value);
  uint32_t id = self->next_fiber++;
  iris_value captures[] = {supervisor_value(self), iris_from_int((int32_t)id)};
  iris_value handler = closure_value((void *)supervisor_handler_code, 1, 2, captures);
  iris_drop(fiber_on_complete(child, true, handler));

  if (self->fiber_count == self->fiber_capacity) {
    self->fiber_capacity = self->fiber_capacity == 0 ? 4 : self->fiber_capacity * 2;
    self->fibers = realloc(self->fibers, self->fiber_capacity * sizeof *self->fibers);
    if (self->fibers == NULL) {
      iris_fail("out of memory");
    }
  }
  self->fibers[self->fiber_count++] = (supervised_fiber){id, fiber_value(child)};
  self->count++;
}

enum {
  KILL_CALLBACK,
  KILL_RESUME_JOIN,
};

typedef struct kill_set {
  iris_foreign foreign;
  iris_value util;
  uint32_t completion;
  iris_value context;
  int32_t pending;
  iris_value *cancelers;
  uint32_t canceler_count;
  uint32_t canceler_capacity;
} kill_set;

static void kill_set_release(iris_foreign *foreign, iris_release_context *context) {
  kill_set *self = (kill_set *)foreign;
  iris_release_value(context, self->util);
  iris_release_value(context, self->context);
  for (uint32_t index = 0; index < self->canceler_count; index++) {
    iris_release_value(context, self->cancelers[index]);
  }
  free(self->cancelers);
}

static kill_set *kill_set_new(iris_value util, uint32_t completion, iris_value context) {
  kill_set *self = (kill_set *)iris_foreign_new(sizeof(kill_set), kill_set_release);
  self->util = util;
  self->completion = completion;
  self->context = context;
  self->pending = 0;
  self->cancelers = NULL;
  self->canceler_count = 0;
  self->canceler_capacity = 0;
  return self;
}

static iris_value kill_set_value(kill_set *self) {
  iris_dup_object(&self->foreign.header);
  return iris_from_object(&self->foreign.header);
}

static void kill_set_push(kill_set *self, iris_value canceler) {
  if (self->canceler_count == self->canceler_capacity) {
    self->canceler_capacity = self->canceler_capacity == 0 ? 4 : self->canceler_capacity * 2;
    self->cancelers = realloc(self->cancelers, self->canceler_capacity * sizeof *self->cancelers);
    if (self->cancelers == NULL) {
      iris_fail("out of memory");
    }
  }
  self->cancelers[self->canceler_count++] = canceler;
}

static void kill_set_run_cancelers(kill_set *self) {
  for (uint32_t index = 0; index < self->canceler_count; index++) {
    iris_drop(iris_call_0(iris_dup(self->cancelers[index])));
  }
}

static void kill_set_complete(kill_set *self, iris_value result);

static iris_value kill_set_settled_code(iris_closure *self) {
  kill_set *set = (kill_set *)iris_as_object(iris_closure_capture(self, 0));
  set->pending--;
  if (set->pending == 0) {
    kill_set_complete(set, iris_dup(iris_closure_capture(self, 1)));
  }
  return IRIS_UNIT;
}

static iris_value kill_set_handler_code(iris_closure *self, iris_value result) {
  iris_value captures[] = {iris_dup(iris_closure_capture(self, 0)), iris_dup(result)};
  return closure_value((void *)kill_set_settled_code, 0, 2, captures);
}

static iris_value kill_set_handler(kill_set *self) {
  iris_value captures[] = {kill_set_value(self)};
  return closure_value((void *)kill_set_handler_code, 1, 1, captures);
}

static void kill_set_run(kill_set *self, iris_value error, uint32_t count, const iris_value fibers[]) {
  iris_dup_object(&self->foreign.header);
  self->pending = (int32_t)count;
  if (count == 0) {
    kill_set_complete(self, make_right(self->util, IRIS_UNIT));
  }
  for (uint32_t index = 0; index < count; index++) {
    iris_value canceler = fiber_kill(as_fiber(fibers[index]), iris_dup(error), kill_set_handler(self));
    kill_set_push(self, canceler);
  }
  iris_drop_object(&self->foreign.header);
}

typedef struct supervisor_kill {
  iris_foreign foreign;
  iris_value callback;
  int32_t count;
  uint32_t *ids;
  iris_value *cancelers;
  uint32_t length;
} supervisor_kill;

static void supervisor_kill_release(iris_foreign *foreign, iris_release_context *context) {
  supervisor_kill *self = (supervisor_kill *)foreign;
  iris_release_value(context, self->callback);
  for (uint32_t index = 0; index < self->length; index++) {
    iris_release_value(context, self->cancelers[index]);
  }
  free(self->ids);
  free(self->cancelers);
}

static void supervisor_kill_remove(supervisor_kill *self, uint32_t id) {
  for (uint32_t index = 0; index < self->length; index++) {
    if (self->ids[index] == id) {
      iris_value canceler = self->cancelers[index];
      memmove(&self->ids[index], &self->ids[index + 1], (self->length - index - 1) * sizeof *self->ids);
      memmove(&self->cancelers[index], &self->cancelers[index + 1],
              (self->length - index - 1) * sizeof *self->cancelers);
      self->length--;
      iris_drop(canceler);
      return;
    }
  }
}

static iris_value supervisor_killed_code(iris_closure *self) {
  supervisor_kill *kill = (supervisor_kill *)iris_as_object(iris_closure_capture(self, 0));
  supervisor_kill_remove(kill, (uint32_t)iris_to_int(iris_closure_capture(self, 1)));
  kill->count--;
  if (kill->count == 0) {
    iris_drop(iris_call_0(iris_dup(kill->callback)));
  }
  return IRIS_UNIT;
}

static iris_value supervisor_kill_handler_code(iris_closure *self, iris_value result) {
  (void)result;
  iris_value captures[] = {iris_dup(iris_closure_capture(self, 0)), iris_closure_capture(self, 1)};
  return closure_value((void *)supervisor_killed_code, 0, 2, captures);
}

static iris_value supervisor_cancel_code(iris_closure *self) {
  supervisor_kill *kill = (supervisor_kill *)iris_as_object(iris_closure_capture(self, 0));
  iris_dup_object(&kill->foreign.header);
  for (uint32_t index = 0; index < kill->length; index++) {
    iris_drop(iris_call_0(iris_dup(kill->cancelers[index])));
  }
  iris_drop_object(&kill->foreign.header);
  return IRIS_UNIT;
}

static iris_value supervisor_canceler_code(iris_closure *self, iris_value error) {
  (void)error;
  iris_value captures[] = {iris_dup(iris_closure_capture(self, 0))};
  return node(SYNC, 1, closure_value((void *)supervisor_cancel_code, 0, 1, captures), NONE, NONE);
}

static iris_value supervisor_kill_all(supervisor *self, iris_value error, iris_value callback) {
  if (self->count == 0) {
    iris_drop(iris_call_0(callback));
    iris_drop(error);
    return non_canceler();
  }

  supervised_fiber *fibers = self->fibers;
  uint32_t fiber_count = self->fiber_count;
  self->fibers = NULL;
  self->fiber_count = 0;
  self->fiber_capacity = 0;
  self->next_fiber = 0;

  supervisor_kill *kill = (supervisor_kill *)iris_foreign_new(sizeof(supervisor_kill), supervisor_kill_release);
  kill->callback = callback;
  kill->count = 0;
  kill->ids = malloc((fiber_count + 1) * sizeof *kill->ids);
  kill->cancelers = malloc((fiber_count + 1) * sizeof *kill->cancelers);
  kill->length = 0;
  if (kill->ids == NULL || kill->cancelers == NULL) {
    iris_fail("out of memory");
  }

  for (uint32_t index = 0; index < fiber_count; index++) {
    kill->count++;
    iris_dup_object(&kill->foreign.header);
    iris_value captures[] = {iris_from_object(&kill->foreign.header), iris_from_int((int32_t)fibers[index].id)};
    iris_value handler = closure_value((void *)supervisor_kill_handler_code, 1, 2, captures);
    iris_value canceler = fiber_kill(as_fiber(fibers[index].fiber), iris_dup(error), handler);
    kill->ids[kill->length] = fibers[index].id;
    kill->cancelers[kill->length] = canceler;
    kill->length++;
  }

  self->count = 0;
  for (uint32_t index = 0; index < fiber_count; index++) {
    iris_drop(fibers[index].fiber);
  }
  free(fibers);
  iris_drop(error);

  iris_value captures[] = {iris_from_object(&kill->foreign.header)};
  return closure_value((void *)supervisor_canceler_code, 1, 1, captures);
}

enum {
  PAR_MAP,
  PAR_APPLY,
  PAR_ALT,
  PAR_FORKED,
};

typedef struct par_node {
  uint32_t kind;
  uint32_t parent;
  uint32_t left;
  uint32_t right;
  uint32_t fiber_id;
  bool resolved;
  iris_value function;
  iris_value result;
} par_node;

typedef struct par_fiber {
  uint32_t id;
  iris_value fiber;
} par_fiber;

typedef struct par_kill {
  uint32_t id;
  iris_value set;
} par_kill;

typedef struct par {
  iris_foreign foreign;
  iris_value util;
  iris_value supervisor;
  iris_value callback;
  iris_value interrupt;
  iris_value early;
  par_node *nodes;
  uint32_t node_count;
  uint32_t node_capacity;
  uint32_t root;
  par_fiber *fibers;
  uint32_t fiber_count;
  uint32_t fiber_capacity;
  uint32_t next_fiber;
  par_kill *kills;
  uint32_t kill_count;
  uint32_t kill_capacity;
  uint32_t next_kill;
  bool kills_cleared;
} par;

static void par_release(iris_foreign *foreign, iris_release_context *context) {
  par *self = (par *)foreign;
  iris_value values[] = {self->util, self->supervisor, self->callback, self->interrupt, self->early};
  for (uint32_t index = 0; index < sizeof values / sizeof values[0]; index++) {
    iris_release_value(context, values[index]);
  }
  for (uint32_t index = 0; index < self->node_count; index++) {
    iris_release_value(context, self->nodes[index].function);
    iris_release_value(context, self->nodes[index].result);
  }
  for (uint32_t index = 0; index < self->fiber_count; index++) {
    iris_release_value(context, self->fibers[index].fiber);
  }
  for (uint32_t index = 0; index < self->kill_count; index++) {
    iris_release_value(context, self->kills[index].set);
  }
  free(self->nodes);
  free(self->fibers);
  free(self->kills);
}

static iris_value par_value(par *self) {
  iris_dup_object(&self->foreign.header);
  return iris_from_object(&self->foreign.header);
}

static par *as_par(iris_value value) { return (par *)iris_as_object(value); }

static uint32_t par_node_new(par *self, uint32_t kind, uint32_t parent) {
  if (self->node_count == self->node_capacity) {
    self->node_capacity = self->node_capacity == 0 ? 8 : self->node_capacity * 2;
    self->nodes = realloc(self->nodes, self->node_capacity * sizeof *self->nodes);
    if (self->nodes == NULL) {
      iris_fail("out of memory");
    }
  }
  uint32_t index = self->node_count++;
  self->nodes[index] = (par_node){kind, parent, NO_NODE, NO_NODE, 0, false, NONE, NONE};
  return index;
}

static iris_value par_find_fiber(par *self, uint32_t id) {
  for (uint32_t index = 0; index < self->fiber_count; index++) {
    if (self->fibers[index].id == id) {
      return self->fibers[index].fiber;
    }
  }
  return NONE;
}

static void par_remove_fiber(par *self, uint32_t id) {
  for (uint32_t index = 0; index < self->fiber_count; index++) {
    if (self->fibers[index].id == id) {
      iris_value removed = self->fibers[index].fiber;
      memmove(&self->fibers[index], &self->fibers[index + 1], (self->fiber_count - index - 1) * sizeof *self->fibers);
      self->fiber_count--;
      iris_drop(removed);
      return;
    }
  }
}

static void par_remove_kill(par *self, uint32_t id) {
  for (uint32_t index = 0; index < self->kill_count; index++) {
    if (self->kills[index].id == id) {
      iris_value removed = self->kills[index].set;
      memmove(&self->kills[index], &self->kills[index + 1], (self->kill_count - index - 1) * sizeof *self->kills);
      self->kill_count--;
      iris_drop(removed);
      return;
    }
  }
}

static void par_add_kill(par *self, uint32_t id, kill_set *set) {
  if (self->kills_cleared) {
    return;
  }

  if (self->kill_count == self->kill_capacity) {
    self->kill_capacity = self->kill_capacity == 0 ? 4 : self->kill_capacity * 2;
    self->kills = realloc(self->kills, self->kill_capacity * sizeof *self->kills);
    if (self->kills == NULL) {
      iris_fail("out of memory");
    }
  }
  self->kills[self->kill_count++] = (par_kill){id, kill_set_value(set)};
}

static uint32_t par_pending_fibers(par *self, uint32_t start, iris_value **fibers) {
  uint32_t *stack = malloc((self->node_count + 1) * sizeof *stack);
  *fibers = malloc((self->node_count + 1) * sizeof **fibers);
  if (stack == NULL || *fibers == NULL) {
    iris_fail("out of memory");
  }

  uint32_t depth = 0;
  uint32_t count = 0;
  stack[depth++] = start;
  while (depth > 0) {
    par_node *current = &self->nodes[stack[--depth]];
    switch (current->kind) {
    case PAR_FORKED:
      if (!current->resolved) {
        iris_value found = par_find_fiber(self, current->fiber_id);
        if (found != NONE) {
          (*fibers)[count++] = iris_dup(found);
        }
      }
      break;
    case PAR_MAP:
      stack[depth++] = current->left;
      break;
    default:
      stack[depth++] = current->right;
      stack[depth++] = current->left;
      break;
    }
  }
  free(stack);
  return count;
}

static kill_set *par_kill_tree(par *self, iris_value error, uint32_t start, uint32_t completion, iris_value context,
                               bool registered, uint32_t kill_id) {
  iris_value *fibers;
  uint32_t count = par_pending_fibers(self, start, &fibers);
  kill_set *set = kill_set_new(iris_dup(self->util), completion, context);
  if (registered) {
    par_add_kill(self, kill_id, set);
  }
  kill_set_run(set, error, count, fibers);
  for (uint32_t index = 0; index < count; index++) {
    iris_drop(fibers[index]);
  }
  free(fibers);
  return set;
}

typedef struct join_state {
  iris_foreign foreign;
  iris_value par;
  uint32_t kill_id;
  bool waiting;
  iris_value value;
  uint32_t next;
} join_state;

static void join_state_release(iris_foreign *foreign, iris_release_context *context) {
  join_state *self = (join_state *)foreign;
  iris_release_value(context, self->par);
  iris_release_value(context, self->value);
}

static void par_join(par *self, iris_value result, uint32_t head);

static void kill_set_complete(kill_set *self, iris_value result) {
  if (self->completion == KILL_CALLBACK) {
    iris_drop(iris_call_0(iris_call_1(iris_dup(self->context), result)));
    return;
  }

  iris_drop(result);
  join_state *state = (join_state *)iris_as_object(self->context);
  iris_dup_object(&state->foreign.header);
  par *owner = as_par(state->par);
  par_remove_kill(owner, state->kill_id);
  if (state->waiting) {
    state->waiting = false;
  } else {
    par_join(owner, iris_dup(state->value), state->next);
  }
  iris_drop_object(&state->foreign.header);
}

static bool par_kill_sibling(par *self, uint32_t target, iris_value value, uint32_t next) {
  join_state *state = (join_state *)iris_foreign_new(sizeof(join_state), join_state_release);
  state->par = par_value(self);
  state->kill_id = self->next_kill++;
  state->waiting = true;
  state->value = iris_dup(value);
  state->next = next;

  iris_dup_object(&state->foreign.header);
  kill_set *set = par_kill_tree(self, self->early, target, KILL_RESUME_JOIN,
                                iris_from_object(&state->foreign.header), true, state->kill_id);
  iris_drop_object(&set->foreign.header);

  bool waiting = state->waiting;
  state->waiting = false;
  iris_drop_object(&state->foreign.header);
  return waiting;
}

static void par_join(par *self, iris_value result, uint32_t head) {
  iris_dup_object(&self->foreign.header);
  iris_value fail = NONE;
  iris_value step = NONE;
  if (is_left(self->util, result)) {
    fail = result;
  } else {
    step = result;
  }

  for (;;) {
    if (self->interrupt != NONE) {
      break;
    }

    if (head == NO_NODE) {
      iris_value outcome = iris_dup(fail != NONE ? fail : step);
      iris_drop(iris_call_0(iris_call_1(iris_dup(self->callback), outcome)));
      break;
    }

    if (self->nodes[head].resolved) {
      break;
    }

    par_node *current = &self->nodes[head];
    uint32_t next = current->parent;
    if (current->kind == PAR_MAP) {
      if (fail == NONE) {
        iris_value function = iris_dup(current->function);
        iris_value mapped = make_right(self->util, iris_call_1(function, from_right(self->util, step)));
        current = &self->nodes[head];
        current->result = mapped;
        replace(&step, iris_dup(mapped));
      } else {
        current->result = iris_dup(fail);
      }
      current->resolved = true;
    } else if (current->kind == PAR_APPLY) {
      par_node *left = &self->nodes[current->left];
      par_node *right = &self->nodes[current->right];
      if (fail != NONE) {
        current->result = iris_dup(fail);
        current->resolved = true;
        uint32_t target = left->resolved && left->result == fail ? current->right : current->left;
        if (par_kill_sibling(self, target, fail, next)) {
          break;
        }
      } else if (!left->resolved || !right->resolved) {
        break;
      } else {
        iris_value function = from_right(self->util, left->result);
        iris_value argument = from_right(self->util, right->result);
        iris_value applied = make_right(self->util, iris_call_1(function, argument));
        current = &self->nodes[head];
        current->result = iris_dup(applied);
        current->resolved = true;
        replace(&step, applied);
      }
    } else {
      par_node *left = &self->nodes[current->left];
      par_node *right = &self->nodes[current->right];
      bool left_failed = left->resolved && is_left(self->util, left->result);
      bool right_failed = right->resolved && is_left(self->util, right->result);
      if ((!left->resolved && right_failed) || (!right->resolved && left_failed)) {
        break;
      }

      if (left_failed && right_failed) {
        left = &self->nodes[self->nodes[head].left];
        right = &self->nodes[self->nodes[head].right];
        iris_value chosen = step != NONE && step == left->result ? right->result : left->result;
        replace(&fail, iris_dup(chosen));
        replace(&step, NONE);
        self->nodes[head].result = iris_dup(fail);
        self->nodes[head].resolved = true;
      } else {
        left = &self->nodes[self->nodes[head].left];
        current = &self->nodes[head];
        current->result = iris_dup(step);
        current->resolved = true;
        uint32_t target = step == left->result ? current->right : current->left;
        if (par_kill_sibling(self, target, step, next)) {
          break;
        }
      }
    }

    head = next;
  }

  iris_drop(fail);
  iris_drop(step);
  iris_drop_object(&self->foreign.header);
}

static iris_value par_resolved_code(iris_closure *self) {
  par *owner = as_par(iris_closure_capture(self, 0));
  uint32_t index = (uint32_t)iris_to_int(iris_closure_capture(self, 1));
  iris_value result = iris_closure_capture(self, 2);
  iris_dup_object(&owner->foreign.header);
  par_remove_fiber(owner, owner->nodes[index].fiber_id);
  replace(&owner->nodes[index].result, iris_dup(result));
  owner->nodes[index].resolved = true;
  par_join(owner, iris_dup(result), owner->nodes[index].parent);
  iris_drop_object(&owner->foreign.header);
  return IRIS_UNIT;
}

static iris_value par_resolve_code(iris_closure *self, iris_value result) {
  iris_value captures[] = {iris_dup(iris_closure_capture(self, 0)), iris_closure_capture(self, 1), iris_dup(result)};
  return closure_value((void *)par_resolved_code, 0, 3, captures);
}

static void par_build(par *self, iris_value tree) {
  uint32_t head = NO_NODE;
  uint32_t built = NO_NODE;
  iris_value step = tree;
  bool returning = false;

  for (;;) {
    if (!returning) {
      uint32_t tag = node_tag(step);
      if (tag == MAP) {
        uint32_t index = par_node_new(self, PAR_MAP, head);
        self->nodes[index].function = iris_dup(node_field(step, 0));
        head = index;
        step = take_field(step, 1);
      } else if (tag == APPLY || tag == ALT) {
        uint32_t index = par_node_new(self, tag == APPLY ? PAR_APPLY : PAR_ALT, head);
        self->nodes[index].function = iris_dup(node_field(step, 1));
        head = index;
        step = take_field(step, 0);
      } else {
        uint32_t id = self->next_fiber++;
        uint32_t index = par_node_new(self, PAR_FORKED, head);
        self->nodes[index].fiber_id = id;
        fiber *child = fiber_new(iris_dup(self->util), iris_dup(self->supervisor), step);
        step = NONE;
        iris_value captures[] = {par_value(self), iris_from_int((int32_t)index)};
        iris_value handler = closure_value((void *)par_resolve_code, 1, 2, captures);
        iris_drop(fiber_on_complete(child, false, handler));
        if (self->fiber_count == self->fiber_capacity) {
          self->fiber_capacity = self->fiber_capacity == 0 ? 4 : self->fiber_capacity * 2;
          self->fibers = realloc(self->fibers, self->fiber_capacity * sizeof *self->fibers);
          if (self->fibers == NULL) {
            iris_fail("out of memory");
          }
        }
        self->fibers[self->fiber_count++] = (par_fiber){id, iris_from_object(&child->foreign.header)};
        if (self->supervisor != NONE) {
          supervisor_register(self->supervisor, child);
        }
        built = index;
        returning = true;
      }
      continue;
    }

    if (head == NO_NODE) {
      break;
    }

    par_node *current = &self->nodes[head];
    if (current->kind == PAR_MAP) {
      current->left = built;
      built = head;
      head = current->parent;
    } else if (current->left == NO_NODE) {
      current->left = built;
      step = current->function;
      current->function = NONE;
      returning = false;
    } else {
      current->right = built;
      built = head;
      head = current->parent;
    }
  }

  self->root = built;
  for (uint32_t id = 0; id < self->next_fiber; id++) {
    iris_value found = par_find_fiber(self, id);
    if (found != NONE) {
      iris_dup(found);
      fiber_start(as_fiber(found));
      iris_drop(found);
    }
  }
}

static iris_value par_cancel_pending_code(iris_closure *self) {
  kill_set *set = (kill_set *)iris_as_object(iris_closure_capture(self, 0));
  kill_set_run_cancelers(set);
  return non_canceler();
}

static iris_value par_cancel_async_code(iris_closure *self, iris_value callback) {
  (void)callback;
  iris_value captures[] = {iris_dup(iris_closure_capture(self, 0))};
  return closure_value((void *)par_cancel_pending_code, 0, 1, captures);
}

static iris_value par_cancel_canceler_code(iris_closure *self, iris_value error) {
  (void)error;
  iris_value captures[] = {iris_dup(iris_closure_capture(self, 0))};
  return node(ASYNC, 1, closure_value((void *)par_cancel_async_code, 1, 1, captures), NONE, NONE);
}

static iris_value par_cancel(par *self, iris_value error, iris_value callback) {
  replace(&self->interrupt, make_left(self->util, iris_dup(error)));
  par_kill *kills = self->kills;
  uint32_t kill_count = self->kill_count;
  self->kills = NULL;
  self->kill_count = 0;
  self->kill_capacity = 0;
  self->kills_cleared = true;
  for (uint32_t index = 0; index < kill_count; index++) {
    kill_set_run_cancelers((kill_set *)iris_as_object(kills[index].set));
  }
  for (uint32_t index = 0; index < kill_count; index++) {
    iris_drop(kills[index].set);
  }
  free(kills);

  kill_set *set = par_kill_tree(self, error, self->root, KILL_CALLBACK, callback, false, 0);
  iris_drop(error);
  iris_value captures[] = {iris_from_object(&set->foreign.header)};
  return closure_value((void *)par_cancel_canceler_code, 1, 1, captures);
}

static iris_value par_cancel_action_code(iris_closure *self) {
  par *owner = as_par(iris_closure_capture(self, 0));
  return par_cancel(owner, iris_dup(iris_closure_capture(self, 1)), iris_dup(iris_closure_capture(self, 2)));
}

static iris_value par_kill_async_code(iris_closure *self, iris_value callback) {
  iris_value captures[] = {iris_dup(iris_closure_capture(self, 0)), iris_dup(iris_closure_capture(self, 1)),
                           iris_dup(callback)};
  return closure_value((void *)par_cancel_action_code, 0, 3, captures);
}

static iris_value par_canceler_code(iris_closure *self, iris_value error) {
  iris_value captures[] = {iris_dup(iris_closure_capture(self, 0)), iris_dup(error)};
  return node(ASYNC, 1, closure_value((void *)par_kill_async_code, 1, 2, captures), NONE, NONE);
}

static iris_value run_par(iris_value util, iris_value supervisor, iris_value tree, iris_value callback) {
  static iris_string *early_message = NULL;
  static iris_string *early_name = NULL;
  if (early_message == NULL) {
    early_message = iris_string_from_ascii("[ParAff] Early exit");
    early_name = iris_string_from_ascii("Error");
    iris_make_immortal(iris_from_object(&early_message->header));
    iris_make_immortal(iris_from_object(&early_name->header));
  }

  par *self = (par *)iris_foreign_new(sizeof(par), par_release);
  self->util = util;
  self->supervisor = supervisor;
  self->callback = callback;
  self->interrupt = NONE;
  self->early = iris_error_new(early_message, early_name);
  self->nodes = NULL;
  self->node_count = 0;
  self->node_capacity = 0;
  self->root = NO_NODE;
  self->fibers = NULL;
  self->fiber_count = 0;
  self->fiber_capacity = 0;
  self->next_fiber = 0;
  self->kills = NULL;
  self->kill_count = 0;
  self->kill_capacity = 0;
  self->next_kill = 0;
  self->kills_cleared = false;

  par_build(self, tree);

  iris_value captures[] = {iris_from_object(&self->foreign.header)};
  return closure_value((void *)par_canceler_code, 1, 1, captures);
}

static iris_value sequential_action_code(iris_closure *self) {
  return run_par(iris_dup(iris_closure_capture(self, 0)), iris_dup(iris_closure_capture(self, 1)),
                 iris_dup(iris_closure_capture(self, 2)), iris_dup(iris_closure_capture(self, 3)));
}

static iris_value sequential_async_code(iris_closure *self, iris_value callback) {
  iris_value captures[] = {iris_dup(iris_closure_capture(self, 0)), iris_dup(iris_closure_capture(self, 1)),
                           iris_dup(iris_closure_capture(self, 2)), iris_dup(callback)};
  return closure_value((void *)sequential_action_code, 0, 4, captures);
}

static iris_value sequential(iris_value util, iris_value supervisor, iris_value tree) {
  iris_value captures[] = {util, supervisor, tree};
  return node(ASYNC, 1, closure_value((void *)sequential_async_code, 1, 3, captures), NONE, NONE);
}

iris_value Effect_Aff___pure(iris_value value) { return node(PURE, 1, iris_dup(value), NONE, NONE); }

iris_value Effect_Aff___throwError(iris_value error) { return node(THROW, 1, iris_dup(error), NONE, NONE); }

iris_value Effect_Aff___catchError(iris_value aff, iris_object *handler) {
  iris_dup_object(handler);
  return node(CATCH, 2, iris_dup(aff), iris_from_object(handler), NONE);
}

iris_value Effect_Aff___fork(bool immediate, iris_value aff) {
  return node(FORK, 2, iris_from_bool(immediate), iris_dup(aff), NONE);
}

static iris_value map_continuation_code(iris_closure *self, iris_value value) {
  iris_value mapped = iris_call_1(iris_dup(iris_closure_capture(self, 0)), iris_dup(value));
  return node(PURE, 1, mapped, NONE, NONE);
}

iris_value Effect_Aff___map(iris_object *function, iris_value aff) {
  iris_dup_object(function);
  if (node_tag(aff) == PURE) {
    return node(PURE, 1, iris_call_1(iris_from_object(function), iris_dup(node_field(aff, 0))), NONE, NONE);
  }

  iris_value captures[] = {iris_from_object(function)};
  iris_value continuation = closure_value((void *)map_continuation_code, 1, 1, captures);
  return node(BIND, 2, iris_dup(aff), continuation, NONE);
}

iris_value Effect_Aff___bind(iris_value aff, iris_object *continuation) {
  iris_dup_object(continuation);
  return node(BIND, 2, iris_dup(aff), iris_from_object(continuation), NONE);
}

static iris_value delay_clear_code(iris_closure *self) {
  iris_timer_cancel((uint64_t)iris_to_number(iris_closure_capture(self, 1)));
  return iris_call_1(iris_dup(iris_closure_capture(self, 0)), IRIS_UNIT);
}

static iris_value delay_canceler_code(iris_closure *self, iris_value error) {
  (void)error;
  iris_value captures[] = {iris_dup(iris_closure_capture(self, 0)), iris_closure_capture(self, 1)};
  return node(SYNC, 1, closure_value((void *)delay_clear_code, 0, 2, captures), NONE, NONE);
}

static iris_value delay_start_code(iris_closure *self) {
  iris_value right = iris_closure_capture(self, 0);
  double milliseconds = iris_to_number(iris_closure_capture(self, 1));
  iris_value callback = iris_closure_capture(self, 2);
  iris_value resumed = iris_call_1(iris_dup(callback), iris_call_1(iris_dup(right), IRIS_UNIT));
  uint64_t timer = iris_timer_start(milliseconds, milliseconds == 0.0, iris_as_object(resumed));
  iris_drop(resumed);

  iris_value captures[] = {iris_dup(right), iris_from_number((double)timer)};
  return closure_value((void *)delay_canceler_code, 1, 2, captures);
}

static iris_value delay_async_code(iris_closure *self, iris_value callback) {
  iris_value captures[] = {iris_dup(iris_closure_capture(self, 0)), iris_closure_capture(self, 1), iris_dup(callback)};
  return closure_value((void *)delay_start_code, 0, 3, captures);
}

iris_value Effect_Aff___delay(iris_object *right, double milliseconds) {
  iris_dup_object(right);
  iris_value captures[] = {iris_from_object(right), iris_from_number(milliseconds)};
  return node(ASYNC, 1, closure_value((void *)delay_async_code, 1, 2, captures), NONE, NONE);
}

iris_value Effect_Aff___liftEffect(iris_object *effect) {
  iris_dup_object(effect);
  return node(SYNC, 1, iris_from_object(effect), NONE, NONE);
}

iris_value Effect_Aff___parAffMap(iris_object *function, iris_value par) {
  iris_dup_object(function);
  return node(MAP, 2, iris_from_object(function), iris_dup(par), NONE);
}

iris_value Effect_Aff___parAffApply(iris_value function, iris_value argument) {
  return node(APPLY, 2, iris_dup(function), iris_dup(argument), NONE);
}

iris_value Effect_Aff___parAffAlt(iris_value first, iris_value second) {
  return node(ALT, 2, iris_dup(first), iris_dup(second), NONE);
}

static iris_value make_fiber_code(iris_closure *self) {
  fiber *created = fiber_new(iris_dup(iris_closure_capture(self, 0)), NONE, iris_dup(iris_closure_capture(self, 1)));
  iris_value record = fiber_record(created);
  iris_drop_object(&created->foreign.header);
  return record;
}

iris_object *Effect_Aff___makeFiber(iris_object *util, iris_value aff) {
  iris_dup_object(util);
  iris_value captures[] = {iris_from_object(util), iris_dup(aff)};
  return &closure((void *)make_fiber_code, 0, 2, captures)->header;
}

static iris_value make_supervised_fiber_code(iris_closure *self) {
  supervisor *created = (supervisor *)iris_foreign_new(sizeof(supervisor), supervisor_release);
  created->util = iris_dup(iris_closure_capture(self, 0));
  created->fibers = NULL;
  created->fiber_count = 0;
  created->fiber_capacity = 0;
  created->next_fiber = 0;
  created->count = 0;

  iris_value supervisor_handle = iris_from_object(&created->foreign.header);
  fiber *child = fiber_new(iris_dup(iris_closure_capture(self, 0)), iris_dup(supervisor_handle),
                           iris_dup(iris_closure_capture(self, 1)));
  static iris_record_layout layout;
  static const char *const names[] = {"fiber", "supervisor"};
  iris_value values[] = {fiber_record(child), supervisor_handle};
  iris_drop_object(&child->foreign.header);
  return iris_from_object(&iris_record_build(&layout, 2, names, values)->header);
}

iris_object *Effect_Aff___makeSupervisedFiber(iris_object *util, iris_value aff) {
  iris_dup_object(util);
  iris_value captures[] = {iris_from_object(util), iris_dup(aff)};
  return &closure((void *)make_supervised_fiber_code, 0, 2, captures)->header;
}

static iris_value kill_all_code(iris_closure *self) {
  supervisor *target = as_supervisor(iris_closure_capture(self, 1));
  return supervisor_kill_all(target, iris_dup(iris_closure_capture(self, 0)), iris_dup(iris_closure_capture(self, 2)));
}

iris_object *Effect_Aff___killAll(iris_value error, iris_value supervisor_handle, iris_object *callback) {
  iris_dup_object(callback);
  iris_value captures[] = {iris_dup(error), iris_dup(supervisor_handle), iris_from_object(callback)};
  return &closure((void *)kill_all_code, 0, 3, captures)->header;
}

iris_value Effect_Aff___sequential(iris_value par) { return node(SEQUENTIAL, 1, iris_dup(par), NONE, NONE); }

iris_value Effect_Aff__generalBracket(iris_value acquire, iris_object *conditions, iris_object *continuation) {
  iris_dup_object(conditions);
  iris_dup_object(continuation);
  return node(BRACKET, 3, iris_dup(acquire), iris_from_object(conditions), iris_from_object(continuation));
}

iris_value Effect_Aff__makeAff(iris_object *function) {
  iris_dup_object(function);
  return node(ASYNC, 1, iris_from_object(function), NONE, NONE);
}

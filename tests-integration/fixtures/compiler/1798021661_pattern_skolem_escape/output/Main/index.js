export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export const Nothing = "Nothing";
export const Just = ($value0) => ({
  tag: "Just",
  _1: $value0
});
export const Cell = "Cell";
export const Linked = ($value0) => ($value1) => ({
  tag: "Linked",
  _1: $value0,
  _2: $value1
});
export function link(cell) {
  return {
    tag: "Linked",
    _1: cell,
    _2: {
      tag: "Box",
      _1: (x) => x
    }
  };
}
export function escapingEquation($linked) {
  if ($linked.tag === "Linked" && $linked._2.tag === "Box") {
    const { _1: f } = $linked._2;
    const $scrutinee = f(1 | 0);
    return f("text");
  } else {
    throw new Error("Pattern match failure");
  }
}
export function escapingEquations($box) {
  return ($a) => {
    if ($box.tag === "Box") {
      const { _1: f } = $box;
      const y = $a;
      return f(y);
    }
    const y$1 = $a;
    return y$1;
  };
}
export function escapingGuard($int) {
  const $scrutinee = link("Cell");
  if ($scrutinee.tag === "Linked" && $scrutinee._2.tag === "Box") {
    const { _1: f } = $scrutinee._2;
    return f("text");
  }
  if (true) {
    return "other";
  }
  throw new Error("Pattern match failure");
}
export function validConstructor($box) {
  if ($box.tag === "Box" && $box._1.tag === "Just") {
    return 1 | 0;
  }
  if ($box.tag === "Box" && $box._1 === "Nothing") {
    return 0 | 0;
  }
  throw new Error("Pattern match failure");
}
export function validRecord($box) {
  if ($box.tag === "Box" && $box._1.value === "Nothing") {
    return 0 | 0;
  }
  return 1 | 0;
}
export function validEquation($box) {
  if ($box.tag === "Box") {
    const { _1: f } = $box;
    return f(1 | 0);
  } else {
    throw new Error("Pattern match failure");
  }
}
export function validLambda($box) {
  if ($box.tag === "Box") {
    const { _1: f } = $box;
    return f(1 | 0);
  } else {
    throw new Error("Pattern match failure");
  }
}
export function validLet(x) {
  if (x.tag === "Box") {
    const { _1: f } = x;
    return f(1 | 0);
  } else {
    throw new Error("Pattern match failure");
  }
}
export function validGuard(x) {
  if (x.tag === "Box") {
    const { _1: f } = x;
    return f(1 | 0);
  }
  if (true) {
    return 1 | 0;
  }
  throw new Error("Pattern match failure");
}
export const escapingCase = (() => {
  const $scrutinee = link("Cell");
  if ($scrutinee.tag === "Linked" && $scrutinee._2.tag === "Box") {
    const { _1: f } = $scrutinee._2;
    return f("text");
  }
  throw new Error("Pattern match failure");
})();
export const escapingLet = (() => {
  const $scrutinee = link("Cell");
  if ($scrutinee.tag === "Linked" && $scrutinee._2.tag === "Box") {
    const { _1: f } = $scrutinee._2;
    return f("text");
  } else {
    throw new Error("Pattern match failure");
  }
})();

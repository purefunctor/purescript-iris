export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function unbox($box) {
  if ($box.tag === "Box") {
    const { _1: value } = $box;
    return value;
  } else {
    throw new Error("Pattern match failure");
  }
}
export function makeFirst(unit) {
  const call = (n) => {
    const $scrutinee = make(n);
    if (Array.isArray($scrutinee) && $scrutinee.length === 1) {
      const record = $scrutinee[0];
      return record.run(1 | 0);
    }
    return 0 | 0;
  };
  const make = (n$1) => {
    const ignored = ($argument0) => {
      return call(n$1);
    };
    return [identities];
  };
  return make;
}
export function callFirst(unit) {
  const make = (n) => {
    const ignored = ($argument0) => {
      return call(n);
    };
    return [identities];
  };
  const call = (n$1) => {
    const $scrutinee = make(n$1);
    if (Array.isArray($scrutinee) && $scrutinee.length === 1) {
      const record = $scrutinee[0];
      return record.run(1 | 0);
    }
    return 0 | 0;
  };
  return make;
}
export function annotated(unit) {
  const use = (box) => {
    if (link(box)) {
      return unbox(box).run(true);
    } else {
      return unbox(box).run(false);
    }
  };
  const link = (box$1) => {
    if (start(0 | 0)) {
      return true;
    } else {
      return use(box$1);
    }
  };
  const start = ($int) => {
    return link(boxed);
  };
  return link(boxed);
}
export const identities = { run: (value) => value };
export const boxed = {
  tag: "Box",
  _1: identities
};

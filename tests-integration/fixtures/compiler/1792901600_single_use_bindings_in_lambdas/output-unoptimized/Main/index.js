export function sharedIntegerAdd(left) {
  return (right) => {
    const total = left + right | 0;
    return (value) => total + value | 0;
  };
}
export function sharedRecord(value) {
  const record = { value };
  return ($unit) => record;
}
export function directUse(left) {
  return (right) => {
    const total = left + right | 0;
    return /* @__PURE__ */ Math.imul(total, 2 | 0);
  };
}
export function branchUse(flag) {
  return (left) => {
    return (right) => {
      const total = left + right | 0;
      if (flag) {
        return total;
      } else {
        return 0 | 0;
      }
    };
  };
}

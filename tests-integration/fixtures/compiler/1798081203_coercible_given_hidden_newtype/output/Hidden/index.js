export function run(a) {
  return (k) => {
    return /* @__PURE__ */ k({})(a);
  };
}

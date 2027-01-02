export function apply($function) {
  return (value) => {
    return $function(value);
  };
}
export const argument = /* @__PURE__ */ apply((value) => value);
export const functionPosition = /* @__PURE__ */ (($function) => $function)(apply);

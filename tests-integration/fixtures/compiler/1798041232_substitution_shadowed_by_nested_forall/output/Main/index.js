export const Proxy = "Proxy";
export function constant(a) {
  return ($b) => {
    return a;
  };
}
export function constantProxy(a) {
  return ($proxy) => {
    return a;
  };
}
export const prefix = constant(constant)("ignored");
export const operator = constant(constant)("ignored");
export const polykinded = constantProxy(constantProxy)("Proxy");
export const applied = constant(constant)("ignored")(1 | 0)(true);

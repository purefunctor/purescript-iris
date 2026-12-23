export const Proxy = "Proxy";
export function use($function) {
  return ($proxy) => {
    return "Proxy";
  };
}
export function open($record) {
  return 0 | 0;
}
export function test(s) {
  return use(open)(s);
}

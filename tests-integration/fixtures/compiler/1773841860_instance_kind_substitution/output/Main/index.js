export const Proxy = "Proxy";
export function use(dictionary) {
  return dictionary.use;
}
export function use1(rowToListRowXsDict) {
  return { use: "Proxy" };
}
export const test = use(use1({}));

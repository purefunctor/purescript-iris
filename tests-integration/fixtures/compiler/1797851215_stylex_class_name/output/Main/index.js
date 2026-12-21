import * as $stylex from "@stylexjs/stylex";
export function button(enabled) {
  return $stylex.props([styles.base, enabled && styles.active]).className;
}
export function dynamic(style) {
  return $stylex.props(style).className;
}
export const styles = $stylex.create({
  base: { color: "red" },
  active: { color: "blue" }
});
export const base = $stylex.props(styles.base).className;

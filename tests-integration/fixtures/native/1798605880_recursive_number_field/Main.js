export const makeNaN = function (payload) {
  return Number.NaN;
};

export const payload = function (value) {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getInt32(4);
};

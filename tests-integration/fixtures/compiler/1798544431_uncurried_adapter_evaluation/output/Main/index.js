import * as Data_Function_Uncurried from "../Data.Function.Uncurried/index.js";
export function invoke(f) {
  return (input) => {
    return Data_Function_Uncurried.mkFn2(Data_Function_Uncurried.runFn2(Data_Function_Uncurried.mkFn2(Data_Function_Uncurried.runFn2(Data_Function_Uncurried.mkFn2(f)))))(input(3 | 0), input(7 | 0));
  };
}
export function partial(f) {
  return (input) => {
    return Data_Function_Uncurried.runFn2(Data_Function_Uncurried.mkFn2(Data_Function_Uncurried.runFn2(f)))(input(4 | 0));
  };
}
export function applyField(r) {
  return Data_Function_Uncurried.mkFn2(r.call)(5 | 0, 2 | 0);
}
export function applyArgument(r) {
  return Data_Function_Uncurried.mkFn2(r.call)(5 | 0, 2 | 0);
}
export function applyLocal(make) {
  const callback = make(4 | 0).call;
  return Data_Function_Uncurried.mkFn2(callback)(5 | 0, 2 | 0);
}
export function applyCaptured(make) {
  const callback = make(4 | 0).call;
  return Data_Function_Uncurried.mkFn2((x) => callback(x))(5 | 0, 2 | 0);
}
export function applyInside(make) {
  return Data_Function_Uncurried.mkFn2((x) => {
    const callback = make(4 | 0).call;
    return callback(x);
  })(5 | 0, 2 | 0);
}
export function applyNested(make) {
  const callback = make(4 | 0).call;
  return Data_Function_Uncurried.mkFn2(Data_Function_Uncurried.runFn2((x, y) => callback(x)(y)))(5 | 0, 2 | 0);
}
export function applyAfterDiscard(r) {
  const callback = r.call;
  const unused = Data_Function_Uncurried.runFn2(Data_Function_Uncurried.mkFn2(callback));
  return callback(5 | 0)(2 | 0);
}
export function applyAfterCapture(r) {
  return ((callback) => {
    const unused = Data_Function_Uncurried.runFn2((x, y) => callback(x)(y));
    return callback;
  })(r.call)(5 | 0)(2 | 0);
}
export function applyComputed(f) {
  return (input) => {
    return (r) => {
      const first = input(1 | 0);
      const $function = Data_Function_Uncurried.mkFn2(f);
      const unused = Data_Function_Uncurried.mkFn2(f);
      const $result = r.call;
      return $function(first, $result(6 | 0, 2 | 0));
    };
  };
}
export function applyProjected(f) {
  return (r) => {
    const unused = r.call;
    const $result = r.call;
    const result = $result(5 | 0, 2 | 0);
    return Data_Function_Uncurried.mkFn2(f)(result, 7 | 0);
  };
}
export function applyAdapted(r) {
  const callback = Data_Function_Uncurried.runFn2(r.call);
  return Data_Function_Uncurried.mkFn2(callback)(5 | 0, 2 | 0);
}
export function applyPartial(r) {
  return Data_Function_Uncurried.mkFn2((x) => Data_Function_Uncurried.runFn2(r.call)(x))(5 | 0, 2 | 0);
}
export function applyReturned(f) {
  return (r) => {
    const unused = Data_Function_Uncurried.mkFn2(f)(1 | 0, 2 | 0);
    const $result = Data_Function_Uncurried.runFn2(r.call);
    return $result(5 | 0)(2 | 0);
  };
}
export function applyAlias(f) {
  return (r) => {
    const unused = Data_Function_Uncurried.mkFn2(f)(1 | 0, 2 | 0);
    const $result = Data_Function_Uncurried.runFn2(r.call);
    return $result(5 | 0)(2 | 0);
  };
}
export function parser(action) {
  return (pos, ok, err) => action(pos)(Data_Function_Uncurried.runFn2(ok))(err);
}
export function parse(action) {
  return (pos) => {
    return (ok) => {
      return (err) => {
        return action(pos, Data_Function_Uncurried.mkFn2(ok), err);
      };
    };
  };
}
export function orElse(first) {
  return (second) => {
    return (pos, ok, err) => {
      const ok$1 = Data_Function_Uncurried.runFn2(ok);
      return first(pos, Data_Function_Uncurried.mkFn2(ok$1), ($int) => second(pos, Data_Function_Uncurried.mkFn2(ok$1), err));
    };
  };
}

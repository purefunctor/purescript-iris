export function discardLeft($function) {
  return (value) => {
    return value;
  };
}
export function discardForall($function) {
  return (value) => {
    return value;
  };
}
export function choose($function) {
  return ($function$1) => {
    return $function;
  };
}
export function bind($int) {
  return ($function) => {
    return 5 | 0;
  };
}
export function map($function) {
  return ($int) => {
    return $function(1 | 0);
  };
}
export function apply($function) {
  return ($int) => {
    return 6 | 0;
  };
}
export const infix_ = /* @__PURE__ */ (() => {
  return discardLeft((partialDict) => {
    return (value) => {
      if (value === (1 | 0)) {
        return 2 | 0;
      }
      throw new Error("Pattern match failure");
    };
  })(1 | 0);
})();
export const operator = /* @__PURE__ */ (() => {
  return discardLeft((partialDict) => {
    return (value) => {
      if (value === (1 | 0)) {
        return 2 | 0;
      }
      throw new Error("Pattern match failure");
    };
  })(2 | 0);
})();
export const operatorBranch = /* @__PURE__ */ (() => {
  return discardForall((partialDict) => {
    return choose(($a) => 3 | 0)((value) => {
      if (value === (1 | 0)) {
        return 2 | 0;
      }
      throw new Error("Pattern match failure");
    });
  })(3 | 0);
})();
export const doBlock = /* @__PURE__ */ (() => {
  return bind((partialDict) => {
    if ((1 | 0) === (1 | 0)) {
      return 2 | 0;
    }
    throw new Error("Pattern match failure");
  })((first) => {
    return (partialDict$1) => {
      return bind((partialDict$2) => {
        if (first === (1 | 0)) {
          return 2 | 0;
        }
        throw new Error("Pattern match failure");
      })((second) => {
        return (partialDict$3) => {
          if (second === (1 | 0)) {
            return 2 | 0;
          }
          throw new Error("Pattern match failure");
        };
      });
    };
  });
})();
export const adoBlock = /* @__PURE__ */ (() => {
  return apply((partialDict) => {
    return map((first) => {
      return (second) => {
        if (first === (1 | 0)) {
          return second;
        }
        throw new Error("Pattern match failure");
      };
    })((partialDict$1) => {
      if ((1 | 0) === (1 | 0)) {
        return 2 | 0;
      }
      throw new Error("Pattern match failure");
    });
  })((partialDict$2) => {
    if ((1 | 0) === (1 | 0)) {
      return 2 | 0;
    }
    throw new Error("Pattern match failure");
  });
})();
export const infixUnsigned = /* @__PURE__ */ (() => {
  return discardLeft((partialDict) => {
    return (value) => {
      if (value === (1 | 0)) {
        return 2 | 0;
      }
      throw new Error("Pattern match failure");
    };
  })(4 | 0);
})();
export const doUnsigned = /* @__PURE__ */ (() => {
  return bind((partialDict) => {
    if ((1 | 0) === (1 | 0)) {
      return 2 | 0;
    }
    throw new Error("Pattern match failure");
  })((first) => (partialDict$1) => first);
})();
export const adoUnsigned = /* @__PURE__ */ (() => {
  return apply((partialDict) => {
    return map((first) => (second) => second)((partialDict$1) => {
      if ((1 | 0) === (1 | 0)) {
        return 2 | 0;
      }
      throw new Error("Pattern match failure");
    });
  })((partialDict$2) => 3 | 0);
})();

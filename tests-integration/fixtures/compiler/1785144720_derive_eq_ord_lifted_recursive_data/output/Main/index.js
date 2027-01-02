export function eqMu(eq1FDict) {
  return { eq: (left) => {
    return (right) => {
      const left0 = left;
      const right0 = right;
      if (eq1FDict.eq1(eqMu(eq1FDict))(left0)(right0)) {
        return true;
      } else {
        return false;
      }
    };
  } };
}
export function ordMu(ord1FDict) {
  return {
    Eq0: () => eqMu(ord1FDict.Eq10()),
    compare: (left) => {
      return (right) => {
        const left0 = left;
        const right0 = right;
        const $scrutinee = ord1FDict.compare1(ordMu(ord1FDict))(left0)(right0);
        if ($scrutinee === "EQ") {
          return "EQ";
        }
        const ordering = $scrutinee;
        return ordering;
      };
    }
  };
}

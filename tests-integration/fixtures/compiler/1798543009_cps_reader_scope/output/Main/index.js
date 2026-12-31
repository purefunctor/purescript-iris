import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Control_Monad_Reader_Class from "../Control.Monad.Reader.Class/index.js";
import * as Uncurried_Reader from "../Uncurried.Reader/index.js";
import * as Uncurried_ReaderT from "../Uncurried.ReaderT/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function link(path) {
  return (environment, state0, more, lift_, error, done) => {
    return more(($unit) => {
      return more(($unit$1) => {
        const a = environment + path;
        return more(($unit$2) => done(state0, a, Data_Unit.unit));
      });
    });
  };
}
export function links(root) {
  return Uncurried_Reader.runReader(root)(/* @__PURE__ */ bindReaderTStringIdentityDictBind(/* @__PURE__ */ Control_Monad_Reader_Class.local(Uncurried_ReaderT.monadReaderReaderT)((section74) => section74 + "/billing")(link("/invoice")))((invoice) => /* @__PURE__ */ bindReaderTStringIdentityDictBind(link("/home"))((home) => /* @__PURE__ */ applicativeReaderTStringIdentityDictPure({
    invoice,
    home
  }))));
}
const bindReaderTStringIdentityDictBind = /* @__PURE__ */ Control_Bind.bind(Uncurried_ReaderT.bindReaderT);
const applicativeReaderTStringIdentityDictPure = /* @__PURE__ */ Control_Applicative.pure(Uncurried_ReaderT.applicativeReaderT);

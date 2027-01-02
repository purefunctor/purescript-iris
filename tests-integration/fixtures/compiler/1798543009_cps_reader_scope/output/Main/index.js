import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Control_Monad_Reader_Class from "../Control.Monad.Reader.Class/index.js";
import * as Uncurried_Reader from "../Uncurried.Reader/index.js";
import * as Uncurried_ReaderT from "../Uncurried.ReaderT/index.js";
export function link(path) {
  return bindReaderTStringIdentityDictBind(Control_Monad_Reader_Class.ask(Uncurried_ReaderT.monadAskReaderT))((root) => applicativeReaderTStringIdentityDictPure(root + path));
}
export function links(root) {
  return Uncurried_Reader.runReader(root)(bindReaderTStringIdentityDictBind(Control_Monad_Reader_Class.local(Uncurried_ReaderT.monadReaderReaderT)((section74) => section74 + "/billing")(link("/invoice")))((invoice) => bindReaderTStringIdentityDictBind(link("/home"))((home) => applicativeReaderTStringIdentityDictPure({
    invoice,
    home
  }))));
}
const bindReaderTStringIdentityDictBind = /* @__PURE__ */ Control_Bind.bind(Uncurried_ReaderT.bindReaderT);
const applicativeReaderTStringIdentityDictPure = /* @__PURE__ */ Control_Applicative.pure(Uncurried_ReaderT.applicativeReaderT);

module Main where

import Iris.Effect (class Extend)
import Type.Proxy (Proxy(..))

newtype Console = Console Int

newtype Http = Http Int

newtype Metrics = Metrics Int

extend :: forall services added extended. Extend services added extended => Proxy services -> Proxy added -> Proxy extended
extend _ _ = Proxy

closed :: Proxy (console :: Console, http :: Http, metrics :: Metrics)
closed = extend (Proxy :: Proxy (console :: Console)) (Proxy :: Proxy (http :: Http, metrics :: Metrics))

inferred services = extend services (Proxy :: Proxy (http :: Http))

instantiated :: Proxy (console :: Console, http :: Http)
instantiated = inferred (Proxy :: Proxy (console :: Console))

relabelled = extend (Proxy :: Proxy (http :: Http)) (Proxy :: Proxy (http :: Metrics))

duplicated = extend (Proxy :: Proxy (http :: Http)) (Proxy :: Proxy (backup :: Http))

duplicatedAdded = extend (Proxy :: Proxy (console :: Console)) (Proxy :: Proxy (backup :: Http, http :: Http))

hidden = inferred (Proxy :: Proxy (http :: Metrics))

module Main where

import Iris.Effect (class Extend, Services, type (&))

newtype Console = Console Int

newtype Http = Http Int

newtype Metrics = Metrics Int

newtype Tagged value = Tagged value

data Box :: Services -> Type
data Box services = Box

extend :: forall services added extended. Extend services added extended => Box services -> Box added -> Box extended
extend _ _ = Box

closed :: Box (Console & Http & Metrics)
closed = extend (Box :: Box Console) (Box :: Box (Http & Metrics))

inferred services = extend services (Box :: Box Http)

instantiated :: Box (Console & Http)
instantiated = inferred (Box :: Box Console)

retyped = extend (Box :: Box (Tagged Int)) (Box :: Box (Tagged String))

duplicated = extend (Box :: Box Http) (Box :: Box Http)

overlapping = extend (Box :: Box (Console & Http)) (Box :: Box (Http & Metrics))

hidden = inferred (Box :: Box (Console & Http))

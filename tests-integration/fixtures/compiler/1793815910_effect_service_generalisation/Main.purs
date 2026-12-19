module Main where

import Iris.Effect (class Has, Environment, getService, type (&))
import Iris.Effect.Environment ((&))
import Iris.Effect.Environment as Environment
import Services (Console(..), Http(..))

lookup :: forall @service services. Has service services => Environment services -> service
lookup = getService

inferred environment = case lookup @Console environment of
  Console value -> value

multiple environment =
  { console: lookup @Console environment
  , http: lookup @Http environment
  }

delayed :: forall tail. Has Console (Http & tail) => Environment (Http & tail) -> Console
delayed = lookup @Console

inferredValue :: Int
inferredValue = inferred (Environment.singleton (Console 37))

multipleValue :: { console :: Console, http :: Http }
multipleValue = multiple (Console 19 & Http 23)

delayedValue :: Console
delayedValue = delayed (Http 4 & Console 61)

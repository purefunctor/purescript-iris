module Main where

import Prelude

import Effect (Effect)
import Library as Library

foreign import record :: String -> Effect Unit

main :: Effect Unit
main = do
  record "start"
  name <- pure "Iris"
  record name

andThen :: forall f a b. Apply f => f a -> f b -> f b
andThen first second = first *> second

paired :: String -> Effect Unit
paired name =
  let start = record "start"
      finish = record name
  in andThen start finish

ignored :: String -> Effect Unit
ignored name =
  let action = record name
  in Library.ignore action

repeated :: String -> Effect Unit
repeated name =
  let action = record name
  in do
    Library.ignore action
    Library.ignore action

direct :: String -> Effect Unit
direct name = Library.ignoreResult (record name)

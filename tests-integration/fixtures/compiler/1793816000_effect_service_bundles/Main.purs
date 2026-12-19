module Main where

import Prelude

import Services (First(..), Second(..), Shop, Tagged(..))
import Iris.Effect (class Has, Environment, getService, type (&))
import Iris.Effect.Environment ((&))

reading :: forall services. Has (Shop & First) services => Environment services -> Int
reading services = case getService services, getService services of
  First first, Second second -> first * 100 + second

inferred services = reading services

ranked
  :: forall services
   . Has Shop services
  => (forall other. Has (First & Second) other => Environment other -> Int)
  -> Environment services
  -> Int
ranked action = action

tagged :: forall value services. Has (First & Tagged value & Second) services => Environment services -> value
tagged services = case getService services of
  Tagged value -> value

readingValue :: Int
readingValue = reading (First 3 & Second 7)

inferredValue :: Int
inferredValue = inferred (First 11 & Second 13)

rankedValue :: Int
rankedValue = ranked reading (Second 2 & First 5)

taggedValue :: String
taggedValue = tagged (First 0 & Second 0 & Tagged "tagged")

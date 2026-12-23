module Main where

import Prelude

import Data.Maybe (Maybe(..))

data Pair a b = Pair a b

nothing :: forall a. Maybe a
nothing = Nothing

describe :: forall a. Maybe a -> String
describe (Just _) = "just"
describe Nothing = "nothing"

equation (Pair (Pair value _ :: forall a. Pair (Maybe a) Int) _) = describe value

lambda = (\(Pair (Pair value _ :: forall a. Pair (Maybe a) Int) _) -> describe value)
  (Pair (Pair Nothing 1) 2)

guard :: String
guard
  | (Just value :: forall a. Maybe a) <- nothing = describe (Just value)
  | (value :: forall a. Maybe a) <- nothing, text <- describe value = text
  | true = "other"

results :: Array String
results = [ equation (Pair (Pair Nothing 1) 2), lambda, guard ]

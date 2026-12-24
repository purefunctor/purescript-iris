module Main where

import Prelude

import Hidden (Age, age)
import Safe.Coerce (coerce)

same :: forall a. a -> a -> a
same value _ = value

advance count = convert count (same age age)

convert count value = if count == 0 then (coerce value :: Int) else advance (count - 1)

module Main where

import Prelude

same :: forall a. a -> a -> a
same value _ = value

advance count right = render count (same count count) right

render count left right = if count == 0 then show left <> show right else advance (count - 1) right

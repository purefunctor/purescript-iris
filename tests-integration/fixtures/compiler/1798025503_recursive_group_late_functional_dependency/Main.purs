module Main where

import Prelude

class Element container element | container -> element where
  element :: container -> element

instance Element (Array Int) Int where
  element _ = 42

same :: forall a. a -> a -> a
same value _ = value

advance count = render count (same [ count ] [ count ])

render count value = if count == 0 then show (element value) else advance (count - 1)

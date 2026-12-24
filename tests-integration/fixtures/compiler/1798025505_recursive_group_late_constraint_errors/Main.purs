module Main where

import Prelude

class Element container element | container -> element where
  element :: container -> element

instance Element (Array Int) Int where
  element _ = 42

data Opaque = Opaque

same :: forall a. a -> a -> a
same value _ = value

advanceMissing count = missing count (same Opaque Opaque)

missing count value = if count == 0 then show value else advanceMissing (count - 1)

advanceMismatch count = mismatch count (same [ count ] [ count ])

mismatch count value = if count == 0 then "a" <> element value else advanceMismatch (count - 1)

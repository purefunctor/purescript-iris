module Main where

import Library (Box)
import Safe.Coerce (coerce)

toString :: Box Int -> Box String
toString = coerce

toBoolean :: Box Int -> Box Boolean
toBoolean = coerce

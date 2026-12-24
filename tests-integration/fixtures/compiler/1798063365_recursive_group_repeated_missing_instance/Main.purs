module Main where

import Prelude

data Opaque = Opaque

step n = if n == 0 then "a" else third n Opaque

third n o = if n == 0 then show o <> show o else step (n - 1)

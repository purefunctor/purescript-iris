module Main where

import Prim.TypeError (class Warn, Beside, Quote, Text)

class Free a where
  free :: a -> Int

data Box = Box

instance Warn (Beside (Text "free ") (Quote b)) => Free Box where
  free _ = 1

newtype Wrapped = Wrapped Box

derive newtype instance Free Wrapped

used = free (Wrapped Box)

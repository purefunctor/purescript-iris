module Main where

import Prelude

class Walk a where
  walk :: a -> Int

data Self = Self

instance Walk Self where
  walk = walk

newtype Wrapped = Wrapped Wrapped

derive newtype instance Walk Wrapped

instance Walk a => Walk (Array a) where
  walk _ = 1

data Element = Element

instance Walk Element where
  walk = const (\_ -> 1) (walk [ Element ])

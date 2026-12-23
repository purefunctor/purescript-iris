module Main where

class Shown a where
  shown :: a -> Int

data Unit = Unit

pair :: forall a b. Shown a => Shown b => a -> b -> Int
pair _ _ = 0

declared :: Int
declared = pair Unit Unit

inferred = pair Unit Unit

class Sized a where
  sized :: a -> Int

instance Sized Unit where
  sized _ = pair Unit Unit

module Main where

data Item = Item

class Other a where
  other :: a -> Int

class Poly a where
  poly :: forall b. Other b => a -> b -> Int

instance Other Int where
  other _ = 1

instance Poly Item where
  poly :: forall b. Other b => Poly Item => Item -> b -> Int
  poly = \_ _ -> 1

result :: Int
result = poly Item 1

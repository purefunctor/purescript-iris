module Main where

class Number a where
  number :: a -> Int

instance Number Int where
  number _ = 1

instance Number Boolean where
  number _ = 2

class Picker f where
  pick :: forall a b. Number a => Number b => f -> a -> b -> Array Int

data Swapped = Swapped

instance Picker Swapped where
  pick :: forall a b. Number b => Number a => Swapped -> a -> b -> Array Int
  pick _ a b = [ number a, number b ]

swapped :: Array Int
swapped = pick Swapped 0 true

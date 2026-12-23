module Main where

data Pair a b = Pair a b

infixl 6 type Pair as +++
infixr 6 type Pair as ***

class Consume a b where
  consume :: a -> b -> Int

instance Consume (Int +++ a *** b) b where
  consume _ _ = 1

module Main where

data Pair a b = Pair a b

infixr 3 type Pair as ***

class Consume a b where
  consume :: a -> b -> Int

instance Consume (a ??? Int) a where
  consume _ _ = 1

instance Consume (a ??? b ??? a) b where
  consume _ _ = 1

instance Consume (a ??? Int *** a) Int where
  consume _ _ = 1

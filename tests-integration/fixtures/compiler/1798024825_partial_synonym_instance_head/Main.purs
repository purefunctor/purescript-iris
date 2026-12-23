module Main where

type First a b c = a
type Second a b = b

class Consume a b where
  consume :: a -> b -> Int

instance Consume (First a Int) a where
  consume _ _ = 1

instance Consume (First (Second a) a) a where
  consume _ _ = 1

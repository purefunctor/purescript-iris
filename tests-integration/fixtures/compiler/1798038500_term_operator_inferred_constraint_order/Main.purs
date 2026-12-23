module Main where

class First a where
  first :: a -> Int

class Second a where
  second :: a -> Int

both :: forall a. a -> forall b. Second b => b -> Int
both _ b = second b

infixl 2 both as <+>

prefix x y = both (first x) y

operator x y = first x <+> y

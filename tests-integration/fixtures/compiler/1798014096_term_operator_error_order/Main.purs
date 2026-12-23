module Main where

class First a where
  first :: a -> Int

class Second a where
  second :: a -> Int

data Missing = Missing

both :: forall a. a -> forall b. Second b => b -> Int
both _ b = second b

unary :: Int -> Int
unary a = a

infixl 2 both as <+>
infixl 2 unary as <->

instances = first Missing <+> Missing

tooManyArguments = "left" <-> "right"

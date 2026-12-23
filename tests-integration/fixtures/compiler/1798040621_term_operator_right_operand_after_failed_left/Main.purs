module Main where

data Missing = Missing

class First a where
  first :: a -> Int

same :: forall a. a -> a
same a = a

unary :: Int -> Int
unary a = a

infixl 2 same as <+>
infixl 2 unary as <->

unknownLeft = missing <+> first Missing

leftNotFunction = "left" <+> first Missing

tooManyArguments :: Int
tooManyArguments = 1 <-> first Missing

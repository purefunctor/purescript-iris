module Main where

type Count = Int
type List a = Array a

class Name a where
  name :: a -> String

instance Name Count where
  name _ = "Count"
else instance Name (List a) where
  name _ = "List"
else instance Name ((->) Int a) where
  name _ = "(->) Int"
else instance Name (Char -> a) where
  name _ = "Char ->"
else instance Name a where
  name _ = "other"

count = name 1

list = name [ 1 ]

prefixArrow = name (\(n :: Int) -> n)

infixArrow :: (->) Char Int -> String
infixArrow = name

other = name "string"

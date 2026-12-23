module Main where

foreign import data Nominal :: Type -> Type

data Tree a b c = Tree (Fields a b c)

type Fields a b c = { child :: Tree a b c, nominal :: Nominal b, value :: a }

data Poly a = Poly (PolyFields a)

type PolyFields a = { child :: Poly a }

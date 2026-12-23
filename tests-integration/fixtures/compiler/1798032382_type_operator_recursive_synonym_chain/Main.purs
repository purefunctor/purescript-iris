module Main where

type Loop :: Type -> Type -> Type
type Loop a b = Loop a b
infixl 6 type Loop as ***

data Pair a b = Pair
infixr 5 type Pair as \/

type Mixed = Int *** Int \/ String

type Repeated = Int *** Int \/ Int *** Int

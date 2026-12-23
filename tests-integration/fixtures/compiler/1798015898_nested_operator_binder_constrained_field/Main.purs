module Main where

data Opaque = Opaque
data Pair a b = Pair a b
data Needs a b = Needs (Show a => Pair a a) b

infixr 7 Pair as :+:
infixr 6 Needs as :*:

class Show a where
  show :: a -> String

invent :: Needs Opaque Int -> Opaque -> String
invent (_ :+: _ :*: _) = show

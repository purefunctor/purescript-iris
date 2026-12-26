module Main where

data Pair a b = Pair a b

infixr 4 Pair as /\

class C a where
  c :: a -> Int

f :: (C Int => Pair Int Int) -> Int
f (a /\ _) = c a

g :: (C Int => Pair Int Int) -> Int
g (Pair a _) = c a

module Main where

data T = T Int Int Int

infixr 5 T as :>

data U = U Int

infixr 5 U as :<

data Z = Z

infixr 5 Z as :!

data Pair a b = Pair a b

infixr 4 Pair as /\

f :: (Int -> T) -> Int
f (a :> b) = a

g (a :> b) = a

h :: T -> Int
h (a :> b) = a

i (a :< b) = a

j (a :! b) = a

k :: Pair Int (Int -> T) -> Int
k (_ /\ a :> b) = a

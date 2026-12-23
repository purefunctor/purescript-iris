module Main where

foreign import data F :: Int + Int -> Type

data T :: Type -> Type
data T a = T (forall (x :: Int + Int). F x)

type S a b = T a

infixl 6 type S as +

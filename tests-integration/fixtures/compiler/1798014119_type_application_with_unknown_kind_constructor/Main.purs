module Main where

foreign import data Wrap :: forall (f :: Type -> Type -> Type). f Type Type

x :: Wrap Int -> Wrap Int
x a = a

module Main where

foreign import data W :: forall (f :: Type -> Type -> Type). f Type (f Type Type)

infixr 5 type W as %

x :: (Int % Int) -> Int
x _ = 0

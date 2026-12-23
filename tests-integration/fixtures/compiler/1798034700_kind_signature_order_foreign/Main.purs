module Main where

data First :: Type -> Type
data First a = First (forall (x :: First Int). Second x)

foreign import data Second :: First Int -> Type

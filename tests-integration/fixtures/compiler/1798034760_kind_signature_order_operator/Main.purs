module Main where

data First :: Type -> Type
data First a = First (forall (x :: Int * First Int). Second x)

data Second :: Int * First Int -> Type
data Second a = Second

data Pair :: Type -> Type -> Type
data Pair a b = Pair (First a) (First b)

infixr 5 type Pair as *

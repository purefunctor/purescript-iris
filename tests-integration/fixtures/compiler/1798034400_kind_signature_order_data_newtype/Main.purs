module Main where

data First :: Type -> Type
data First a = First (forall (x :: First Int). Second x)

data Second :: First Int -> Type
data Second a = Second

newtype Outer :: Type -> Type
newtype Outer a = Outer (forall (x :: Outer Int). Inner x)

newtype Inner :: Outer Int -> Type
newtype Inner a = Inner Int

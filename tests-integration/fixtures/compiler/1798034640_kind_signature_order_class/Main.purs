module Main where

data First :: Type -> Type
data First a = First (forall (x :: First Int). Class x => Second x)

class Class :: First Int -> Constraint
class Class a

data Second :: First Int -> Type
data Second a = Second

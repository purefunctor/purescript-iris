module Main where

data Phantom a = Phantom

data EveryArgument :: (Type -> Type -> Type) -> Type -> Type -> Type
data EveryArgument f a b = EveryArgument (f a b)

data NestedArgument f a = NestedArgument (f (Phantom a))

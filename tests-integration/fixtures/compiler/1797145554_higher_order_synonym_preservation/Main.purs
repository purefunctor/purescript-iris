module Main where

data Box (f :: Type -> Type) = Box

type Local a = forall (f :: Type -> Type). f a -> Int
type Independent f a = Box f -> f a -> a

keep :: forall a. a -> { local :: Local Int, independent :: Independent Array Int } -> a
keep x _ = x

result x = keep x x

module Main where

type Three a b c = a
infixl 6 type Three as +++

type Apply f x = f x
infixr 0 type Apply as $

type Run f = f Int

type Second :: forall k. k -> Type -> Type
type Second a b = b

type Fixed :: Type -> Type -> Type -> Type
type Fixed a b c = a

runs :: Run (Three Int String)
runs = 1

applies :: Int +++ String $ Boolean
applies = 1

discarded :: Second (Fixed Int String) Int
discarded = 1

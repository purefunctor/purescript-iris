module Main where

type K = Type -> Type

data D (f :: K) a = D (f Int)

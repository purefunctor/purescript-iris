module Main where

import Safe.Coerce (coerce)

data K1

data K2

data Unsafe k = Unsafe (forall (f :: forall j. j -> Type) (a :: k). (forall (c :: K1). f c) -> f a)

data Harmless k = Harmless (forall (f :: forall j. j -> Type) (a :: k). f a -> f a)

data Monomorphic k = Monomorphic (forall (f :: k -> Type) (a :: k). f a -> f a)

unsafe :: Unsafe K1 -> Unsafe K2
unsafe = coerce

harmless :: Harmless K1 -> Harmless K2
harmless = coerce

monomorphic :: Monomorphic K1 -> Monomorphic K2
monomorphic = coerce

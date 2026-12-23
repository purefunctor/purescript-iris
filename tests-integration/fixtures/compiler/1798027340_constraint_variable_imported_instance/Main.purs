module Main where

import Library (Dict(..), Pair(..), names)

data Proxy :: Type -> Type
data Proxy a = Proxy

class First a where
  first :: a

instance First Int where
  first = 1

class Second a where
  second :: a

instance Second Int where
  second = 2

class Third a where
  third :: a

instance Third Int where
  third = 3

makePair :: forall (c :: Constraint) (d :: Constraint) (e :: Constraint). Proxy (c => Int) -> Proxy (d => Int) -> Proxy (e => Int) -> (c => Int) -> (d => Int) -> (e => Int) -> Pair c (Dict d) e
makePair _ _ _ c d e = Pair c (Dict d) e

pair = makePair (Proxy :: Proxy (First Int => Int)) (Proxy :: Proxy (Second Int => Int)) (Proxy :: Proxy (Third Int => Int)) first second third

fromInstance :: Array Int
fromInstance = names pair

useGiven :: forall (c :: Constraint) (d :: Constraint) (e :: Constraint). c => d => e => Pair c (Dict d) e -> Array Int
useGiven value = names value

fromGiven :: Array Int
fromGiven = useGiven pair

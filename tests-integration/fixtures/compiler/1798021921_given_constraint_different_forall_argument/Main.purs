module Main where

data Proxy a = Proxy

class C a where
  value :: Proxy a -> Int

class Show a

class Eq a

swapped :: C (forall a b. a -> b -> a) => Int
swapped = value (Proxy :: Proxy (forall a b. a -> b -> b))

shadowed :: C (forall a. a -> (forall a. a -> a) -> a) => Int
shadowed = value (Proxy :: Proxy (forall x. x -> (forall y. y -> x) -> x))

outerVariable :: forall b. C (forall a. a -> b) => Proxy b -> Int
outerVariable _ = value (Proxy :: Proxy (forall a. a -> a))

binderKinds :: C (forall (a :: Type). Int) => Int
binderKinds = value (Proxy :: Proxy (forall (a :: Type -> Type). Int))

constraintOrder :: C (forall a. Show a => Eq a => a) => Int
constraintOrder = value (Proxy :: Proxy (forall a. Eq a => Show a => a))

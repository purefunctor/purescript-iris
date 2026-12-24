module Main where

data Proxy a = Proxy

class C a where
  value :: Proxy a -> Int

class Show a

sameNames :: C (forall a. a -> a) => Int
sameNames = value (Proxy :: Proxy (forall a. a -> a))

renamed :: C (forall a b. a -> b -> a) => Int
renamed = value (Proxy :: Proxy (forall x y. x -> y -> x))

shadowed :: C (forall a. a -> (forall a. a -> a) -> a) => Int
shadowed = value (Proxy :: Proxy (forall x. x -> (forall y. y -> y) -> x))

constrained :: C (forall a. Show a => a -> a) => Int
constrained = value (Proxy :: Proxy (forall b. Show b => b -> b))

nestedInRecord :: C (forall a. { f :: forall b. b -> a }) => Int
nestedInRecord = value (Proxy :: Proxy (forall x. { f :: forall y. y -> x }))

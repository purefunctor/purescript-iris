module Main where

data Box a = Box a

useField :: { f :: forall a. a -> a } -> Int
useField { f } = f 0

useMonomorphic :: { f :: Int -> Int } -> Int
useMonomorphic { f } = f 0

applyFlipped :: forall a b. a -> (a -> b) -> b
applyFlipped a f = f a

infixl 1 applyFlipped as #

recordField :: Box (forall a. a -> a) -> Int
recordField (Box f) = { f: f } # useField

recordPun :: { f :: forall a. a -> a } -> Int
recordPun { f } = { f } # useField

instantiatedField :: Box (forall a. a -> a) -> Int
instantiatedField (Box f) = { f: f } # useMonomorphic

localRecord :: Box (forall a. a -> a) -> Int
localRecord (Box f) = let record = { f: f } in record.f 0

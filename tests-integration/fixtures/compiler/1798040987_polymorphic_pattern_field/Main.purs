module Main where

data Box a = Box a

data Cell a = Cell

useIdentity :: Box (forall a. a -> a) -> Int
useIdentity (Box f) = f 0

empty :: forall a. Box a
empty = empty

choose :: forall a. a -> a -> a
choose a _ = a

swapper :: forall a. Cell a -> Box (a -> a)
swapper _ = Box (\x -> x)

applyFlipped :: forall a b. a -> (a -> b) -> b
applyFlipped a f = f a

infixl 1 applyFlipped as #

constructorField :: Box (forall a. a -> a) -> Int
constructorField (Box f) = Box f # useIdentity

constructorGuard :: Box (forall a. a -> a) -> Int
constructorGuard (Box f)
  | box <- Box f = useIdentity box
  | true = 0

recordPun :: { f :: forall a. a -> a } -> Int
recordPun { f } = Box f # useIdentity

recordField :: forall r. { f :: forall a. a -> a | r } -> Int
recordField { f: g } = Box g # useIdentity

nestedField :: Box { f :: forall a. a -> a } -> Int
nestedField (Box { f }) = Box f # useIdentity

instantiatedField :: Box (forall a. a -> a) -> Int
instantiatedField (Box f) = f 1

localName :: Box Int
localName = choose polymorphic (Box 1)
  where
  polymorphic = empty

escapingField cell = case swapper cell of
  Box f -> Box f # useIdentity

module Main where

data Box a = Box a

data Tuple a b = Tuple a b

data Cell a = Cell

data Effect a = Effect

bind :: forall a b. Effect a -> (a -> Effect b) -> Effect b
bind _ _ = Effect

pure :: forall a. a -> Effect a
pure _ = Effect

effect :: Effect { f :: forall a. a -> a }
effect = Effect

newRecord :: forall a. Effect { box :: Box (a -> a), cell :: Cell a }
newRecord = Effect

newFunction :: forall a. Effect { cell :: Cell a, make :: forall b. b -> Box (a -> a) }
newFunction = Effect

useIdentity :: Box (forall a. a -> a) -> Int
useIdentity _ = 0

applyFlipped :: forall a b. a -> (a -> b) -> b
applyFlipped a f = f a

infixl 1 applyFlipped as #

validPun = do
  { f } <- effect
  pure (Box f # useIdentity)

validField = do
  { f: g } <- effect
  pure (Box g # useIdentity)

validNamed = do
  record@{ f } <- effect
  pure (Box f # useIdentity)

validInstantiations = do
  { f } <- effect
  pure (Tuple (f 1) (f "text"))

escapingPun = do
  { box, cell } <- newRecord
  pure (useIdentity box)

escapingField = do
  { box: box } <- newRecord
  pure (useIdentity box)

escapingPolymorphicField = do
  { cell, make } <- newFunction
  pure (useIdentity (make 1))

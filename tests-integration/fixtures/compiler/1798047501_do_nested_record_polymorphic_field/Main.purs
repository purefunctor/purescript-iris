module Main where

data Box a = Box a

data Tuple a b = Tuple a b

data Cell a = Cell

data Effect a = Effect

bind :: forall a b. Effect a -> (a -> Effect b) -> Effect b
bind _ _ = Effect

pure :: forall a. a -> Effect a
pure _ = Effect

nested :: Effect { inner :: { f :: forall a. a -> a } }
nested = Effect

deeplyNested :: Effect { outer :: { inner :: { f :: forall a. a -> a }, size :: Int } }
deeplyNested = Effect

newRecord :: forall a. Effect { inner :: { box :: Box (a -> a), cell :: Cell a } }
newRecord = Effect

newFunction :: forall a. Effect { inner :: { cell :: Cell a, make :: forall b. b -> Box (a -> a) } }
newFunction = Effect

useIdentity :: Box (forall a. a -> a) -> Int
useIdentity _ = 0

validNested = do
  { inner: { f } } <- nested
  pure (useIdentity (Box f))

validInstantiations = do
  { inner: { f: g } } <- nested
  pure (Tuple (g 1) (g "text"))

validDeeplyNested = do
  { outer: { inner: { f }, size } } <- deeplyNested
  pure (Tuple size (useIdentity (Box f)))

escapingField = do
  { inner: { box } } <- newRecord
  pure (useIdentity box)

escapingPolymorphicField = do
  { inner: { make } } <- newFunction
  pure (useIdentity (make 1))

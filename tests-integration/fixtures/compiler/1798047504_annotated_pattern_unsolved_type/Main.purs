module Main where

data Box a = Box a

data Tuple a b = Tuple a b

data Cell a = Cell

data Effect a = Effect

map :: forall a b. (a -> b) -> Effect a -> Effect b
map _ _ = Effect

bind :: forall a b. Effect a -> (a -> Effect b) -> Effect b
bind _ _ = Effect

pure :: forall a. a -> Effect a
pure _ = Effect

effect :: Effect (Box (forall a. a -> a))
effect = Effect

newPair :: forall a. Effect (Tuple (Cell a) (a -> a))
newPair = Effect

validAdo = ado
  Box (f :: forall a. a -> a) <- effect
  in Tuple (f 1) (f "text")

validDo = do
  Box (f :: forall a. a -> a) <- effect
  pure (Tuple (f 1) (f "text"))

validLocal :: Box (forall a. a -> a) -> Tuple Int String
validLocal box = apply box
  where
  apply (Box (f :: forall a. a -> a)) = Tuple (f 1) (f "text")

escapingAdo = ado
  Tuple _ (f :: forall a. a -> a) <- newPair
  in Tuple (f 1) (f "text")

escapingDo = do
  Tuple _ (f :: forall a. a -> a) <- newPair
  pure (Tuple (f 1) (f "text"))

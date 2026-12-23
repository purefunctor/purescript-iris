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

newPair :: forall a. Effect (Tuple (Cell a) (Box (a -> a)))
newPair = Effect

useIdentity :: Box (forall a. a -> a) -> Int
useIdentity _ = 0

applyFlipped :: forall a b. a -> (a -> b) -> b
applyFlipped a f = f a

infixl 1 applyFlipped as #

increment :: Int -> Int
increment x = x

same :: forall a. a -> a -> Int
same _ _ = 0

validLet :: Box (forall a. a -> a) -> Int
validLet (Box f) = let g = f in Box g # useIdentity

validWhere :: Box (forall a. a -> a) -> Int
validWhere (Box f) = Box g # useIdentity
  where
  g = f

validChain :: Box (forall a. a -> a) -> Int
validChain (Box f) =
  let
    g = f
    h = g
  in
    Box h # useIdentity

validDo = do
  { f } <- effect
  let g = f
  pure (Box g # useIdentity)

validInstantiated :: Int
validInstantiated = let g = \x -> x in same (Box g) (Box increment)

escapingDo = do
  Tuple _ box <- newPair
  let alias = box
  pure (useIdentity alias)

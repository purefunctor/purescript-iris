module Main where

data Box a = Box a

data Maybe a = Nothing | Just a

data Cell a = Cell

data Linked a = Linked (Cell a) (Box (a -> a))

link :: forall a. Cell a -> Linked a
link cell = Linked cell (Box (\x -> x))

swapper :: forall a. Cell a -> Box (a -> a)
swapper _ = Box (\x -> x)

useIdentity :: Box (forall a. a -> a) -> Int
useIdentity _ = 0

escapingEquation (Linked _ (Box f :: Box (forall a. a -> a))) = let _ = f 1 in f "text"

escapingEquations (Box f) y = f y
escapingEquations (_ :: Box (forall a. a -> a)) y = y

escapingCase cell = case link cell of
  Linked _ (Box f :: Box (forall a. a -> a)) -> f "text"

escapingLet cell =
  let
    (Linked _ (Box f :: Box (forall a. a -> a))) = link cell
  in
    f "text"

escapingGuard cell
  | Linked _ (Box f :: Box (forall a. a -> a)) <- link cell = f "text"
  | true = "other"

escapingUnannotatedCase cell = case swapper cell of
  box -> useIdentity box

escapingUnannotatedLet cell =
  let
    (Box f) = swapper cell
  in
    useIdentity (Box f)

validConstructor :: Box (forall a. Maybe a) -> Int
validConstructor (Box (Just _)) = 1
validConstructor (Box Nothing) = 0

validRecord :: Box { value :: forall a. Maybe a } -> Int
validRecord (Box { value: Nothing }) = 0
validRecord _ = 1

validEquation :: Box (forall a. a -> a) -> Int
validEquation (Box f :: Box (forall a. a -> a)) = f 1

validLambda :: Box (forall a. a -> a) -> Int
validLambda = \(Box f :: Box (forall a. a -> a)) -> f 1

validLet :: Box (forall a. a -> a) -> Int
validLet x =
  let
    (Box f :: Box (forall a. a -> a)) = x
  in
    f 1

validGuard :: Box (forall a. a -> a) -> Int
validGuard x
  | (Box f :: Box (forall a. a -> a)) <- x = f 1
  | true = 1

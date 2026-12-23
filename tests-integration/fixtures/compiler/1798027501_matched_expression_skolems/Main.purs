module Main where

data Box a = Box a

data Pair a b = Pair a b

infixr 5 Pair as :|

data Maybe a = Nothing | Just a

make :: forall a. Int -> Box (a -> a)
make _ = Box (\x -> x)

useIdentity :: (forall a. a -> a) -> Int
useIdentity f = f 0

useBox :: Box (forall a. a -> a) -> Int
useBox _ = 0

length :: forall a. Array a -> Int
length _ = 0

annotatedLet :: Int
annotatedLet = let (Box f :: Box (forall a. a -> a)) = make 1 in f 1

annotatedCase :: Int
annotatedCase = case make 1 of
  (box :: Box (forall a. a -> a)) -> useBox box

annotatedBranches :: Int
annotatedBranches = case make 1 of
  (Box f :: Box (forall a. a -> a)) | false -> f 1
  box -> 0

unannotatedLet :: Int
unannotatedLet = let (Box f) = make 1 in useIdentity f

unannotatedCase :: Int
unannotatedCase = case make 1 of
  box -> useBox box

unannotatedConstructor :: Int
unannotatedConstructor = case make 1 of
  Box f -> useIdentity f

unannotatedNested :: Int
unannotatedNested = case make 1 of
  outer -> case outer of
    inner -> useBox inner

namedField :: Box (forall a. Maybe a) -> Int
namedField (Box value@Nothing) = length [value]
namedField _ = 1

namedOperand :: Pair (forall a. Maybe a) Int -> Int
namedOperand (value@Nothing :| _) = length [value]
namedOperand _ = 1

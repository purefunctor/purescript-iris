module Main where

import Prim.Coerce (class Coercible)

data Box a = Box a

type role Box nominal

data Wrap a = Wrap a

type role Wrap representational

escaping
  :: forall x z
   . Coercible (Box { f :: forall a. a -> x }) (Box { f :: forall b. b -> b })
  => z
  -> Int
escaping _ = 0

escapingWrap
  :: forall x z
   . Coercible (Wrap (forall a. a -> x)) (Wrap (forall b. b -> b))
  => z
  -> Int
escapingWrap _ = 0

solvable
  :: forall x z
   . Coercible (Box { f :: forall a. a -> x }) (Box { f :: forall b. b -> Int })
  => z
  -> Int
solvable _ = 0

consume :: (forall z. z -> Int) -> Int -> Int
consume f n = f n

bind :: (forall z. z -> Int) -> (Int -> Int) -> Int
bind f k = k (f 0)

map :: (Int -> Int) -> (forall z. z -> Int) -> Int
map k f = k (f 0)

apply :: Int -> (forall z. z -> Int) -> Int
apply _ f = f 0

escapingApplication :: Int
escapingApplication = consume escaping 0

escapingInfix :: Int
escapingInfix = escaping `consume` 0

escapingWrapApplication :: Int
escapingWrapApplication = consume escapingWrap 0

escapingWrapInfix :: Int
escapingWrapInfix = escapingWrap `consume` 0

escapingDo :: Int
escapingDo = do
  x <- escaping
  x

escapingAdo :: Int
escapingAdo = ado
  x <- escaping
  in x

solvableInfix :: Int
solvableInfix = solvable `consume` 0

solvableDo :: Int
solvableDo = do
  x <- solvable
  x

solvableAdo :: Int
solvableAdo = ado
  x <- solvable
  in x

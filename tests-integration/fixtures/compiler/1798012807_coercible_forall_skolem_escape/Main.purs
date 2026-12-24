module Main where

import Prim.RowList (class RowToList, Cons, Nil)
import Safe.Coerce (coerce)

data Proxy a = Proxy

data Box a = Box a

type role Box nominal

data Wrap a = Wrap a

type role Wrap representational

makeBox :: forall t. t -> Box (forall a. a -> t)
makeBox t = Box (\_ -> t)

makeWrap :: forall t. t -> Wrap (forall a. a -> t)
makeWrap t = Wrap (\_ -> t)

makeRow :: forall t. t -> Proxy (field :: forall a. a -> t)
makeRow _ = Proxy

rowToList :: forall row list. RowToList row list => Proxy row -> Proxy list
rowToList _ = Proxy

escapingNominal = \t -> (coerce (makeBox t) :: Box (forall b. b -> b))

escapingRepresentational = \t -> (coerce (makeWrap t) :: Wrap (forall b. b -> b))

escapingRowToList = \t -> (rowToList (makeRow t) :: Proxy (Cons "field" (forall b. b -> b) Nil))

solvable = \t -> (coerce (makeBox t) :: Box (forall b. b -> Int))

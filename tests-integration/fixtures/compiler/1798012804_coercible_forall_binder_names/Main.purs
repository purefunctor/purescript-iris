module Main where

import Safe.Coerce (coerce)

data Box a = Box a

type role Box nominal

coerceNominal :: Box (forall a. a -> a) -> Box (forall b. b -> b)
coerceNominal x = coerce x

data Wrap a = Wrap a

type role Wrap representational

coerceRepresentational :: Wrap (forall a. a -> a) -> Wrap (forall b. b -> b)
coerceRepresentational x = coerce x

coerceVariableHead :: forall f. f (forall a. a -> a) -> f (forall b. b -> b)
coerceVariableHead x = coerce x

coerceDifferent :: Box (forall a b. a -> b -> a) -> Box (forall c d. c -> d -> d)
coerceDifferent x = coerce x

coerceBinderKinds :: Wrap (forall (a :: Type -> Type). Int) -> Wrap (forall (b :: Type). Int)
coerceBinderKinds x = coerce x

module Main where

import Safe.Coerce (coerce)

data Box a = Box a

type role Box nominal

data Wrap a = Wrap a

data Holder :: (Type -> Type) -> Type
data Holder f = Holder (f Int) (f String)

newtype Constant x a = Constant (Box { f :: x -> x })

newtype Polymorphic :: Type -> Type
newtype Polymorphic a = Polymorphic (Box { f :: forall b. b -> b })

box :: forall x. (x -> x) -> Box { f :: x -> x }
box f = Box { f }

wrap :: forall x. (x -> x) -> Wrap (Box { f :: x -> x })
wrap f = Wrap (Box { f })

hold :: forall x. (x -> x) -> Holder (Constant x)
hold f = Holder (Constant (Box { f })) (Constant (Box { f }))

escapingNominal = \f -> (coerce (box f) :: Box { f :: forall a. a -> a })

escapingRepresentational = \f -> (coerce (wrap f) :: Wrap (Box { f :: forall a. a -> a }))

escapingHigherKinded = \f -> (coerce (hold f) :: Holder Polymorphic)

solvable = \f -> (coerce (box f) :: Box { f :: Int -> Int })

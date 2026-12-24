module Main where

import Safe.Coerce (coerce)

data Shared a = Shared a

data Holder :: (Type -> Type) -> Type
data Holder f = Holder (f Int) (f String)

newtype Constant x a = Constant x

newtype Applied f a = Applied (f a)

newtype Varying a = Varying (Shared a)

make :: forall x. x -> Holder (Constant x)
make x = Holder (Constant x) (Constant x)

hold :: forall f. Holder f -> Holder (Applied f)
hold (Holder x y) = Holder (Applied x) (Applied y)

unsolvedArgument = \x -> (coerce (make x) :: Holder Shared)

unsolvedConstructor = \x -> (coerce (hold x) :: Holder Varying)

solvedLater :: Holder Shared -> Holder Varying
solvedLater = \x -> (coerce (hold x) :: Holder Varying)

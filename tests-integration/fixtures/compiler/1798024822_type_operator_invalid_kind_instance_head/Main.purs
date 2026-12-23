module Main where

data Nullary = Nullary

infixr 4 type Nullary as +++

data Unary :: Type -> Type
data Unary a = Unary

infixr 4 type Unary as ?-

data Pair a b = Pair a b

infixr 3 type Pair as ***

class Consume a b where
  consume :: a -> b -> Int

instance Consume a b => Consume (a +++ b) b where
  consume _ _ = 1

instance Consume (a ?- b) b where
  consume _ _ = 1

instance Consume (a +++ Int *** a) Int where
  consume _ _ = 1

module Library where

class Super :: forall k. Type -> Constraint
class Super a where
  super :: a -> Int

class Super a <= Sub a where
  sub :: a -> Int

data Box a = Box a

instance Super Int where
  super value = value

instance Super a => Super (Box a) where
  super (Box value) = super value

instance Super a => Sub (Box a) where
  sub (Box value) = super value

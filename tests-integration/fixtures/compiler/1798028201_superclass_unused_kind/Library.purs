module Library where

class Super :: forall k. Type -> Constraint
class Super a where
  super :: a -> Int

class Super a <= Sub a where
  sub :: a -> Int

class SymbolSuper :: forall (k :: Symbol). Type -> Constraint
class SymbolSuper a where
  symbolSuper :: a -> Int

class SymbolSuper a <= SymbolSub a

data Box a = Box a

instance SymbolSuper Int where
  symbolSuper value = value

instance SymbolSub Int

instance Super Int where
  super value = value

instance Super a => Super (Box a) where
  super (Box value) = super value

instance Super a => Sub (Box a) where
  sub (Box value) = super value

module Main where

data Tagged :: Type -> forall k. k -> Type
data Tagged a b = Tagged a

class Read a where
  read :: a -> Int

instance Read (Tagged Int "label") where
  read (Tagged value) = value

instance Read a => Read (Tagged a Array) where
  read (Tagged value) = read value

class ReadAny :: forall k. (k -> Type) -> Constraint
class ReadAny f where
  readAny :: forall a. f a -> Int

instance ReadAny (Tagged Int) where
  readAny (Tagged value) = value

nested = read (Tagged (Tagged 0) :: Tagged (Tagged Int "label") Array)

partial = readAny (Tagged 0 :: Tagged Int "label")

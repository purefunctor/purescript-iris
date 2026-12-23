module Main where

type BinaryKind = Type -> Type -> Constraint

class Exact :: BinaryKind
class Exact a b

class None :: Type -> Constraint
class None

class Fewer :: Type -> Type -> Constraint
class Fewer a where
  fewer :: a -> Int

instance Fewer Int Int where
  fewer a = a

class FewerKindSynonym :: BinaryKind
class FewerKindSynonym a

class FewerLeading :: forall k. k -> k -> Constraint
class FewerLeading a

class FewerBeforeLate :: Type -> forall k. k -> Constraint
class FewerBeforeLate

useFewer :: Int
useFewer = fewer 1

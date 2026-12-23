module Main where

type Field a = (x :: a)

type Apply :: (Type -> Row Type) -> Type -> Row Type
type Apply f a = f a

type Ignore :: (Type -> Row Type) -> Type
type Ignore f = Int

class Applied (r :: Row Type)
class Ignored a
class Partial (f :: Type -> Row Type)

instance Applied (Apply Field Int)
instance Ignored (Ignore Field)
instance Partial Field

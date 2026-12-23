module Library (Phantom, Declared, Hidden, Synonym) where

data Phantom a = Phantom

data Declared a = Declared a

type role Declared nominal

foreign import data Hidden :: Type -> Type

type Synonym a = Hidden a

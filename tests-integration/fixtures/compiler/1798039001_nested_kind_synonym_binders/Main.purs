module Main where

type K r = forall k. k -> r

data Same :: forall k. k -> k -> Type
data Same a b = Same

data DifferentKinds :: K (K Type)
data DifferentKinds a b = DifferentKinds (Same a b)

newtype DifferentKindsNewtype :: K (K Type)
newtype DifferentKindsNewtype a b = DifferentKindsNewtype (Same a b)

data SameKinds :: K (K Type)
data SameKinds a b = SameKinds (Same a a) (Same b b)

module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data Loose :: forall k. Type -> Type -> Proxy k
foreign import data Late :: Type -> forall k. Type -> Proxy k
foreign import data Take :: Proxy "a" -> Type
foreign import data Both :: Proxy "a" -> Proxy 1 -> Type

type LooseSynonym :: forall k. Type -> Type -> Proxy k
type LooseSynonym a b = Loose a b

infixl 6 type Loose as ??
infixl 6 type LooseSynonym as ?!
infixl 6 type Late as !!
infixl 4 type Both as &&&

type Prefix = Take (Loose Int Int)
type Operator = Take (Int ?? Int)

type LatePrefix = Take (Late Int Int)
type LateOperator = Take (Int !! Int)

type NestedPrefix = Both (Loose Int Int) (LooseSynonym Int Int)
type NestedOperator = Int ?? Int &&& Int ?! Int

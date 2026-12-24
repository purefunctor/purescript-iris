module Main where

import Hidden (Hidden, run)
import Prim.Coerce (class Coercible)
import Safe.Coerce (coerce)

newtype Partial (row :: Row Type) a = Partial Int

type role Partial nominal representational

data Data (row :: Row Type) = Data

type role Data nominal

class Convert a b | a -> b where
  convert :: a -> b

instance Convert a a where
  convert a = a

hidden :: forall a b. Coercible (Hidden (x :: a)) (Hidden (x :: b)) => a -> b
hidden a = convert a

partial :: forall a b. Coercible (Partial (x :: a)) (Partial (x :: b)) => a -> b
partial a = convert a

wrong :: String
wrong = run 1 hidden

given :: forall a b. Coercible (Hidden (x :: a)) (Hidden (x :: b)) => Hidden (x :: a) -> Hidden (x :: b)
given a = coerce a

injective :: forall a b. Coercible (Data (x :: a)) (Data (x :: b)) => a -> b
injective a = convert a

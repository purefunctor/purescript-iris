module Main where

import Hidden (Age)
import Prim.Coerce (class Coercible)

class Improve a b | a -> b

instance Improve Int String

class Step a b

instance Improve Int b => Step Int b

ignore :: forall a. Array a -> Int
ignore _ = 0

convert :: forall a b. Coercible Age (Array a) => Step b a => b -> Array a
convert b = convert b

retried :: Coercible Age (Array Int) => Int
retried = ignore (convert 0)

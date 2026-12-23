module Main where

import Hidden (Age, needAge)
import Prim.Coerce (class Coercible)

given :: Coercible Age Int => Int
given = needAge

wanted :: Int
wanted = needAge

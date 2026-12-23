module Hidden (Age, needAge) where

import Prim.Coerce (class Coercible)

newtype Age = Age Int

needAge :: Coercible Age Int => Int
needAge = 0

module Library where

class Measure a where
  measure :: forall z. a -> Int

module Library where

class Measure a where
  measure :: a -> Int

module Library where

data Proxy a = Proxy

class Super a

class Super Proxy <= Measure a where
  measure :: a -> Int

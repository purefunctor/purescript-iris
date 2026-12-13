module Main where

type Ignore a = String

data Box a = Box a

apply :: forall r. Box (forall a b. a -> b -> r) -> r
apply (Box f) = f 0 0

boxed :: Box (forall a b. a -> b -> Array (Ignore b))
boxed = Box (\_ _ -> [])

result = apply boxed

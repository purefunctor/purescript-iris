module Main where

import Prelude

newtype Box a = Box a

instance Functor Box where
  map = liftA1

instance Apply Box where
  apply = ap

instance Applicative Box where
  pure = Box

instance Bind Box where
  bind (Box value) next = next value

instance Monad Box

unbox :: forall a. Box a -> a
unbox (Box value) = value

mapped :: Int
mapped = unbox (map (_ + 1) (Box 1))

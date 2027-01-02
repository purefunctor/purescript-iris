module Main where

import Prelude

newtype Lazy a = Lazy (Unit -> a)

force :: forall a. Lazy a -> a
force (Lazy f) = f unit

instance Functor Lazy where
  map = liftM1

instance Apply Lazy where
  apply = ap

instance Applicative Lazy where
  pure a = Lazy \_ -> a

instance Bind Lazy where
  bind (Lazy a) k = k (a unit)

instance Monad Lazy

incremented :: Lazy Int -> Lazy Int
incremented = map (_ + 1)

combined :: Lazy Int -> Lazy Int -> Lazy Int
combined x y = (+) <$> x <*> y

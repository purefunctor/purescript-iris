module Main where

import Control.Applicative (class Applicative, pure)
import Control.Apply (class Apply, apply)
import Control.Bind (class Bind, bind)
import Control.Monad (class Monad)
import Data.Functor (class Functor, map)

data Box value = Box value

liftApplicative
  :: forall functor value result
   . Applicative functor
  => (value -> result)
  -> functor value
  -> functor result
liftApplicative function value = apply (pure function) value

applyMonad
  :: forall monad value result
   . Monad monad
  => monad (value -> result)
  -> monad value
  -> monad result
applyMonad functions values =
  bind functions (\function -> bind values (\value -> pure (function value)))

instance functorBox :: Functor Box where
  map = liftApplicative

instance applyBox :: Apply Box where
  apply = applyMonad

instance applicativeBox :: Applicative Box where
  pure = Box

instance bindBox :: Bind Box where
  bind (Box value) continuation = continuation value

instance monadBox :: Monad Box

result :: Int
result = case map (\value -> value) (Box 42) of
  Box value -> value

class Seed a where
  seed :: a

class Seed a <= Step a where
  step :: a -> a

instance seedBox :: Seed (Box Int) where
  seed = step (Box result)

instance stepBox :: Step (Box Int) where
  step (Box 0) = seed
  step (Box _) = Box 7

class Test a where
  check :: a -> Int

initialized :: Int
initialized = use result

use :: Int -> Int
use n = case n of
  0 -> 1
  _ -> check n

instance testInt :: Test Int where
  check 0 = initialized
  check _ = 19

-- @inline export combineBox(..).combine arity=2
-- @inline export combineBox(..).duplicate never
-- @inline export combineWrapped.duplicate always
-- @inline export combineCount.combine always
-- @inline export combineKeep.combine never
-- @inline export monoidCount.mempty always
-- @inline export invokeCount.invoke arity=2
module Library where

import Prelude

import Data.Function.Uncurried (Fn2, runFn2)

class Combine a where
  combine :: a -> a -> a
  duplicate :: a -> a

newtype Box a = Box a

instance combineBox :: Semiring a => Combine (Box a) where
  combine (Box x) (Box y) = Box (x * x + y * y)
  duplicate (Box x) = Box (x + x)

newtype Wrapped = Wrapped (Box Int)

derive newtype instance Combine Wrapped

instance combineInt :: Combine Int where
  combine x y = (x + 1) * (y + 2) + x * y
  duplicate x = x + x

newtype Count = Count Int

instance semigroupCount :: Semigroup Count where
  append (Count x) (Count y) = Count (x + y)

instance monoidCount :: Monoid Count where
  mempty = Count 0

count :: Count -> Count -> Count
count (Count x) y = if x <= 0 then y else count (Count (x - 1)) (y <> Count 1)

instance combineCount :: Combine Count where
  combine = count
  duplicate x = count x x

newtype Keep = Keep Int

instance combineKeep :: Combine Keep where
  combine (Keep x) (Keep y) = Keep (x + y)
  duplicate (Keep x) = Keep (x + x)

class Invoke a where
  invoke :: a -> Fn2 Int Int Int -> Int

instance invokeCount :: Invoke Count where
  invoke (Count n) f = runFn2 f n (n * n + n * 3 + n * 4)

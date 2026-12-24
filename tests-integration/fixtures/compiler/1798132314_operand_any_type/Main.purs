module Main where

class Offset a where
  offset :: a -> Int

instance Offset Int where
  offset value = value

class Label a where
  label :: a -> Int

instance Label String where
  label _ = 20

class Combine a where
  combine :: a -> a -> a

instance Combine Int where
  combine left _ = left

class Bind m where
  bind :: forall a b. m a -> (a -> m b) -> m b

class Wrap m where
  wrap :: forall a. a -> m a

data Box a = Box a

instance Bind Box where
  bind (Box value) next = next value

instance Wrap Box where
  wrap = Box

data Pair a b = Pair a b

foreign import coerce :: forall a b. a -> b

anything :: Int -> (forall a. a)
anything _ = coerce (\_ value -> value)

useOffset :: (forall a. Offset a => a -> a) -> Int -> Int
useOffset function value = function value

anyOperand :: Int
anyOperand = anything 1 `useOffset` 2

later x y z w = do
  left <- wrap (offset x)
  middle <- wrap (label y)
  right <- wrap (combine z z)
  wrap (Pair (Pair left middle) (Pair right (offset w)))

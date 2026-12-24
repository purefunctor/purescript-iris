module Main where

data Tuple a b = Tuple a b

class Known a b | a -> b where
  known :: a -> b

instance Known Int Int where
  known value = value

class Pair a b c | a b -> c where
  pair :: a -> b -> c

instance Pair Int b (Tuple Int b) where
  pair first second = Tuple first second

class Describe a where
  describe :: a -> String

instance Describe Int where
  describe _ = "int"

instance (Describe a, Describe b) => Describe (Tuple a b) where
  describe (Tuple first _) = describe first

keep :: forall a b. a -> b -> a
keep value _ = value

same :: forall a. a -> a -> a
same value _ = value

waitsLast first second = keep (describe (pair first second)) (middle first second)

middle first second = keep (same second (known first)) (determines first second)

determines first second = keep (same first (known 0)) (waitsLast first second)

alphaWaits first second = keep (describe (pair first second)) (middleAlpha first second)

middleAlpha first second = keep (same second (known first)) (zetaDetermines first second)

zetaDetermines first second = keep (same first (known 0)) (alphaWaits first second)

data Box a = Box a

class Wrap a b c | a b -> c where
  wrap :: a -> b -> c

instance Wrap Int b (Box b) where
  wrap _ value = Box value

instance Describe (Box a) where
  describe _ = "box"

waitsForBox first second third =
  keep (describe (pair first second)) (middleBox first second third)

middleBox first second third =
  keep (same second (wrap first third)) (determinesBox first second third)

determinesBox first second third =
  keep (same first (known 0)) (waitsForBox first second third)

data Chained a b = Chained a b

class Chain a b c | a b -> c where
  chain :: a -> b -> c

instance Chain Int b (Chained Int b) where
  chain first second = Chained first second

instance (Known b c, Describe c) => Describe (Chained a b) where
  describe (Chained _ second) = describe (known second)

waitsForChain first second =
  keep (describe (chain first second)) (middleChain first second)

middleChain first second =
  keep (same second (known first)) (determinesChain first second)

determinesChain first second =
  keep (same first (known 0)) (waitsForChain first second)

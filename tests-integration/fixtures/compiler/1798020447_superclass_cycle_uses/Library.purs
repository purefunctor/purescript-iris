module Library where

class Measure a where
  measure :: a -> Int

class Growing (Array a) <= Growing a

class Second (Array a) <= First a
class (Measure a, First a) <= Second a

growing :: forall a. Growing a => a -> Int
growing _ = 0

localGrowing :: forall a. Growing a => a -> Int
localGrowing value = growing value

localMeasure :: forall a. Second a => a -> Int
localMeasure value = measure value

module Main where

import Prelude

import Data.Array as Array
import Data.Maybe (Maybe(..))
import Effect.Ref (Ref)

foreign import newRef :: forall a. a -> Ref a

none :: forall a. Unit -> Array a
none _ = []

localName :: Unit -> Int
localName _ = Array.length (single 1)
  where
  empty = none unit

  single :: forall a. a -> Array a
  single value = empty <> [ value ]

partialApplication :: Unit -> Int
partialApplication _ = size 1 + size "a"
  where
  one = const 1

  size :: forall a. a -> Int
  size value = one value

matched :: Unit -> Int
matched _ = case none unit of
  empty -> let
    single :: forall a. a -> Array a
    single value = empty <> [ value ]
    in Array.length (single 1)

letPattern :: Unit -> Int
letPattern _ = Array.length (single 1)
  where
  (empty :: Array _) = none unit

  single :: forall a. a -> Array a
  single value = empty <> [ value ]

escapingArgument :: (forall a. Ref (Maybe a)) -> Ref (Maybe Int)
escapingArgument _ = poly
  where
  cell = newRef Nothing

  poly :: forall a. Ref (Maybe a)
  poly = cell

escapingFunction :: Unit -> Int
escapingFunction _ = Array.length (single 1)
  where
  empty = (\_ -> none unit) unit

  single :: forall a. a -> Array a
  single value = empty <> [ value ]

escapingAnnotation :: Unit -> Int
escapingAnnotation _ = Array.length (single 1)
  where
  empty = (none unit :: Array _)

  single :: forall a. a -> Array a
  single value = empty <> [ value ]

constrainedFunction :: Unit -> Int
constrainedFunction _ = Array.length (single 1)
  where
  empty = mempty unit

  single :: forall a. a -> Array a
  single value = empty <> [ value ]

escapingFunctionAnnotation :: Unit -> Int
escapingFunctionAnnotation _ = Array.length (single 1)
  where
  empty = (none :: Unit -> Array _) unit

  single :: forall a. a -> Array a
  single value = empty <> [ value ]

escapingSignature :: Unit -> Int
escapingSignature _ = Array.length (single 1)
  where
  empty :: Array _
  empty = none unit

  single :: forall a. a -> Array a
  single value = empty <> [ value ]

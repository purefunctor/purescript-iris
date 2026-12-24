module Main where

import Prelude

import Data.Array as Array

functionBody :: Unit -> Int
functionBody _ = Array.length (single 1)
  where
  none _ = mempty

  single :: forall a. a -> Array a
  single value = none unit <> [ value ]

letBody :: Unit -> Int
letBody _ = Array.length (single 1)
  where
  none _ = let size = 1 in mempty

  single :: forall a. a -> Array a
  single value = none unit <> [ value ]

branch :: Boolean -> Int
branch flag = Array.length (single 1)
  where
  none = if flag then mempty else mempty

  single :: forall a. a -> Array a
  single value = none <> [ value ]

lambdaBody :: Unit -> Int
lambdaBody _ = Array.length (single 1)
  where
  none = \_unit -> mempty

  single :: forall a. a -> Array a
  single value = none unit <> [ value ]

lambdaLetBody :: Unit -> Int
lambdaLetBody _ = Array.length (single 1)
  where
  none = \_unit -> let size = 1 in mempty

  single :: forall a. a -> Array a
  single value = none unit <> [ value ]

annotatedBody :: Unit -> Int
annotatedBody _ = Array.length (single 1)
  where
  none _ = (mempty :: forall m. Monoid m => m)

  single :: forall a. a -> Array a
  single value = none unit <> [ value ]

escapingField :: Unit -> Int
escapingField _ = Array.length (single 1)
  where
  record = { none: mempty }

  single :: forall a. a -> Array a
  single value = record.none <> [ value ]

escapingElement :: Unit -> Int
escapingElement _ = Array.length (single 1)
  where
  nested = [ mempty ]

  single :: forall a. a -> Array a
  single value = Array.concat nested <> [ value ]

escapingAnnotation :: Unit -> Int
escapingAnnotation _ = Array.length (single 1)
  where
  none _ = (mempty :: Array _)

  single :: forall a. a -> Array a
  single value = none unit <> [ value ]

escapingPattern :: Unit -> Int
escapingPattern _ = Array.length (single 1)
  where
  none _ = let { size: _ } = { size: 1 } in mempty

  single :: forall a. a -> Array a
  single value = none unit <> [ value ]

escapingGuard :: Unit -> Int
escapingGuard _ = Array.length (single 1)
  where
  none _ | true = mempty

  single :: forall a. a -> Array a
  single value = none unit <> [ value ]

annotatedLocal :: Unit -> Int
annotatedLocal _ = Array.length (single 1)
  where
  none _ = mempty

  single = (\value -> none unit <> [ value ]) :: forall a. a -> Array a

module Main where

import Prelude

import Data.Maybe (Maybe(..), fromMaybe)
import Effect (Effect)
import Effect.Ref as Ref

data Box a = Box a

runner :: { run :: forall a. a -> Effect a }
runner = { run: \value -> pure value }

boxed :: Effect (Box { run :: forall a. a -> Effect a })
boxed = pure (Box runner)

keep :: forall a b. a -> b -> a
keep value _ = value

same :: forall a. a -> a -> a
same value _ = value

exchange :: forall a. Ref.Ref (Maybe a) -> a -> Effect a
exchange ref next = do
  previous <- Ref.read ref
  Ref.write (Just next) ref
  pure (fromMaybe next previous)

text :: Box { run :: forall a. a -> Effect a } -> Effect String
text (Box box) = do
  _ <- box.run 1
  box.run "text"

abstracted :: Effect String
abstracted = user unit >>= text
  where
  user count = keep (same (shared count) boxed) (\_ -> user count)
  shared = \count -> keep
    ( do
        ref <- Ref.new Nothing
        pure (Box { run: \next -> exchange ref next })
    )
    (\_ -> user count)

named :: Effect String
named = user unit >>= text
  where
  user count = keep (same (shared count) boxed) (\_ -> user count)
  shared =
    let
      create count = keep
        ( do
            ref <- Ref.new Nothing
            pure (Box { run: \next -> exchange ref next })
        )
        (\_ -> user count)
    in
      create

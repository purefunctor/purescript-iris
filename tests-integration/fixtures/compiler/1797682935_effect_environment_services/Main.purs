module Main (run) where

import Prelude

import Data.Newtype (class Newtype)
import Effect (Effect)
import Effect.Ref (Ref)
import Effect.Ref as Ref
import Iris.Effect (class Has, Environment, type (&))
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Environment ((&))

type Report = String -> Effect Unit

newtype Pool = Pool String

newtype Metrics = Metrics (Ref Int)

newtype Unrelated = Unrelated Int

newtype Catalogue = Catalogue (Environment (Pool & Metrics))

derive instance Newtype Catalogue _

record :: forall services error. Has Metrics services => Eff services error Unit
record = do
  Metrics lookups <- Eff.service @Metrics
  Eff.liftEffect (Ref.modify_ (_ + 1) lookups)

lookup :: forall services error. Has Pool services => Int -> Eff services error String
lookup bookId = do
  Pool name <- Eff.service @Pool
  pure (name <> "#" <> show bookId)

live :: forall services error. Has (Pool & Metrics) services => Eff services error Catalogue
live = Catalogue <$> Eff.capture

title :: forall services error. Has Catalogue services => Int -> Eff services error String
title bookId = Eff.within @Catalogue do
  record
  lookup bookId

run :: Report -> Effect Unit
run report = do
  lookups <- Ref.new 0
  let
    program = do
      catalogue <- Eff.provide (Pool "primary" & Metrics lookups & Unrelated 0) live
      Eff.provide (catalogue & Pool "shadow") do
        first <- title 1
        second <- title 2
        Eff.liftEffect (report (first <> " " <> second))
  void $ Eff.run program \_ -> do
    count <- Ref.read lookups
    report ("lookups " <> show count)

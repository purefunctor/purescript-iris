module Main (run) where

import Prelude

import Effect (Effect)
import Effect.Ref (Ref)
import Effect.Ref as Ref
import Iris.Effect (class Has, None, type (&))
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Environment ((&))

type Report = String -> Effect Unit

newtype Pool = Pool String

newtype Metrics = Metrics (Ref Int)

newtype Unrelated = Unrelated Int

newtype Catalogue = Catalogue { title :: Int -> Eff None String String }

record :: forall services error. Has Metrics services => Eff services error Unit
record = do
  Metrics lookups <- Eff.service @Metrics
  Eff.liftEffect (Ref.modify_ (_ + 1) lookups)

lookup :: forall services error. Has Pool services => Int -> Eff services error String
lookup bookId = do
  Pool name <- Eff.service @Pool
  pure (name <> "#" <> show bookId)

live :: forall services error. Has (Pool & Metrics) services => Eff services error Catalogue
live = do
  pool <- Eff.service @Pool
  metrics <- Eff.service @Metrics
  let services = pool & metrics
  pure $ Catalogue
    { title: \bookId -> Eff.provide services do
        record
        lookup bookId
    }

title :: forall services. Has Catalogue services => Int -> Eff services String String
title bookId = do
  Catalogue api <- Eff.service @Catalogue
  Eff.expand (api.title bookId)

run :: Report -> Effect Unit
run report = do
  lookups <- Ref.new 0
  let
    program = do
      catalogue <- Eff.provide (Pool "primary" & Metrics lookups) live
      Eff.provide (catalogue & Unrelated 0) do
        first <- title 1
        second <- title 2
        Eff.liftEffect (report (first <> " " <> second))
  void $ Eff.run program \_ -> do
    count <- Ref.read lookups
    report ("lookups " <> show count)

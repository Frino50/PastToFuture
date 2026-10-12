package
{
   import Game.Manager.Effect.Hit.BloodSpurt;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4222")]
   public dynamic class blood_spurt2_mc extends BloodSpurt
   {
      
      public function blood_spurt2_mc()
      {
         super();
         addFrameScript(13,this.frame14);
      }
      
      internal function frame14() : *
      {
         stop();
      }
   }
}


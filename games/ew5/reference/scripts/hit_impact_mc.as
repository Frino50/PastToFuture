package
{
   import Game.Manager.Effect.Hit.ClipAnim;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4377")]
   public dynamic class hit_impact_mc extends ClipAnim
   {
      
      public function hit_impact_mc()
      {
         super();
         addFrameScript(18,this.frame19);
      }
      
      internal function frame19() : *
      {
         stop();
      }
   }
}


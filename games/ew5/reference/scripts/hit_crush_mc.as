package
{
   import Game.Manager.Effect.Hit.ClipAnim;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4359")]
   public dynamic class hit_crush_mc extends ClipAnim
   {
      
      public function hit_crush_mc()
      {
         super();
         addFrameScript(12,this.frame13);
      }
      
      internal function frame13() : *
      {
         stop();
      }
   }
}


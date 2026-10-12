package
{
   import Game.System.GameObject.Character.HeroQueen;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol2266")]
   public dynamic class heroqueen_mc extends HeroQueen
   {
      
      public function heroqueen_mc()
      {
         super();
         addFrameScript(29,this.frame30,37,this.frame38,106,this.frame107,126,this.frame127,137,this.frame138,147,this.frame148,166,this.frame167,200,this.frame201);
      }
      
      internal function frame30() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame38() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame107() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame127() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame138() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame148() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame167() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame201() : *
      {
         stop();
      }
   }
}


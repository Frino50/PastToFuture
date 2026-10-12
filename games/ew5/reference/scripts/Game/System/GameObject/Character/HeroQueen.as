package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class HeroQueen extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function HeroQueen()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         remove();
      }
      
      public function init(param1:*, param2:*, param3:*, param4:int = 0, param5:String = "unit", param6:String = "ally") : *
      {
         setup(this,param1,param2,param3,param4,param5,param6);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(isPaused() == false)
         {
            if(this.currentFrame == 41)
            {
               if(Math.random() < 0.3)
               {
                  mGF.soundMgr.playSoundEffect("voice_heroqueen",1);
               }
            }
            if(this.currentFrame == 64 || this.currentFrame == 67 || this.currentFrame == 70 || this.currentFrame == 73)
            {
               if(setHitTest(this,this.boxHit,3,0.4,"stun",1.2,3,0.5))
               {
                  if(isFaceLeft())
                  {
                     if(this.currentFrame == 64)
                     {
                        mGF.effectMgr.fatalEffect(clip.x - 180,clip.y - 40,1.5,-1);
                     }
                     if(this.currentFrame == 67)
                     {
                        mGF.effectMgr.fatalEffect(clip.x - 250,clip.y - 45,1.5,-1);
                     }
                     if(this.currentFrame == 70)
                     {
                        mGF.effectMgr.fatalEffect(clip.x - 340,clip.y - 40,1.5,-1);
                     }
                     if(this.currentFrame == 73)
                     {
                        mGF.effectMgr.fatalEffect(clip.x - 360,clip.y - 45,1.5,-1);
                     }
                  }
                  else
                  {
                     if(this.currentFrame == 64)
                     {
                        mGF.effectMgr.fatalEffect(clip.x + 180,clip.y - 40,1.5,1);
                     }
                     if(this.currentFrame == 67)
                     {
                        mGF.effectMgr.fatalEffect(clip.x + 250,clip.y - 45,1.5,1);
                     }
                     if(this.currentFrame == 70)
                     {
                        mGF.effectMgr.fatalEffect(clip.x + 340,clip.y - 40,1.5,1);
                     }
                     if(this.currentFrame == 73)
                     {
                        mGF.effectMgr.fatalEffect(clip.x + 360,clip.y - 45,1.5,1);
                     }
                  }
                  mGF.soundMgr.playSoundEffect("hit_stab",0.6);
               }
            }
            if(this.currentFrame == 62)
            {
               mGF.soundMgr.playSoundEffect("se_swing3",0.7);
            }
            update();
         }
         if(isEnableDestroy())
         {
            this.destroy();
         }
      }
   }
}


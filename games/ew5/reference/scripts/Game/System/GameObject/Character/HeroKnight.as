package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class HeroKnight extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function HeroKnight()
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
            if(this.currentFrame == 64)
            {
               if(Math.random() < 0.3)
               {
                  mGF.soundMgr.playSoundEffect("voice_heroknight",0.7);
               }
            }
            if(this.currentFrame == 68 || this.currentFrame == 86)
            {
               if(setHitTest(this,this.boxHit,2,0.2,"stun",0.8,2,0.2))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.fatalEffect(clip.x - 60,clip.y - 50,1.2,-1);
                  }
                  else
                  {
                     mGF.effectMgr.fatalEffect(clip.x + 60,clip.y - 50,1.2,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_slash2",0.6);
               }
            }
            if(this.currentFrame == 111)
            {
               if(setHitTest(this,this.boxHit,3,1,"stun",1.2,6,0.7))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.fatalEffect(clip.x - 90,clip.y - 60,1.8,-1);
                  }
                  else
                  {
                     mGF.effectMgr.fatalEffect(clip.x + 90,clip.y - 60,1.8,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_stab",0.7);
               }
               mGF.soundMgr.playSoundEffect("hit_ground2",1);
            }
            if(this.currentFrame == 76 || this.currentFrame == 94)
            {
               if(setHitTest(this,this.boxHit,2,0.1,"stun",0.6,1,0.2))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.fatalEffect(clip.x + 60,clip.y - 50,1.2,-1);
                  }
                  else
                  {
                     mGF.effectMgr.fatalEffect(clip.x - 60,clip.y - 50,1.2,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_slash2",0.6);
               }
            }
            if(this.currentFrame == 66)
            {
               mGF.soundMgr.playSoundEffect("se_swing2",0.5);
            }
            if(this.currentFrame == 84)
            {
               mGF.soundMgr.playSoundEffect("se_swing2",0.6);
            }
            if(this.currentFrame == 109)
            {
               mGF.soundMgr.playSoundEffect("se_swing2",0.7);
            }
            if(this.currentFrame >= 62 && this.currentFrame <= 80)
            {
               setDashMove(3);
            }
            if(this.currentFrame >= 109 && this.currentFrame <= 112)
            {
               setDashMove(2);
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

